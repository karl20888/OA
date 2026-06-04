//! oa-file: 文件存储抽象（item28）。
//!
//! 提供可插拔的 `FileStore` 适配器接口 + 本地磁盘默认实现（云厂商 s3/oss/cos/minio 留配置位），
//! 以及通用附件元数据表 `sys_attachment` 的上传/下载/列表/删除端点。业务侧（公文扫描件、
//! 培训资料、用印文件、报表导出）只需前端直传本服务、回填 attachment id 关联即可。
//!
//! 安全：磁盘文件名只用 uuid + 扩展名（杜绝路径穿越），原始文件名仅存 DB 列；上传/删除需
//! `file.upload` 权限，下载需登录（`file.read` 已对全角色授予，super_admin 直通）。
use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::Body,
    extract::{DefaultBodyLimit, Multipart, Path, Query, State},
    http::header,
    response::Response,
    routing::{get, post},
    Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppError, AppResult};
use oa_infra::{config::StorageConfig, DbPool};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

// ───────────────────────── FileStore 适配器抽象 ─────────────────────────

#[async_trait]
pub trait FileStore: Send + Sync {
    async fn put(&self, key: &str, bytes: &[u8]) -> AppResult<()>;
    async fn get(&self, key: &str) -> AppResult<Vec<u8>>;
    async fn delete(&self, key: &str) -> AppResult<()>;
    fn kind(&self) -> &'static str;
}

/// 本地磁盘实现（默认）。文件落 `{root}/{key}`。
pub struct LocalFileStore {
    root: PathBuf,
}

impl LocalFileStore {
    pub fn new(root: &str) -> Self {
        Self {
            root: PathBuf::from(root),
        }
    }
}

#[async_trait]
impl FileStore for LocalFileStore {
    async fn put(&self, key: &str, bytes: &[u8]) -> AppResult<()> {
        let path = self.root.join(key);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| AppError::Internal(format!("创建存储目录失败: {e}")))?;
        }
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| AppError::Internal(format!("写文件失败: {e}")))?;
        Ok(())
    }

    async fn get(&self, key: &str) -> AppResult<Vec<u8>> {
        tokio::fs::read(self.root.join(key))
            .await
            .map_err(|_| AppError::NotFound("附件文件不存在或已删除".into()))
    }

    async fn delete(&self, key: &str) -> AppResult<()> {
        // 幂等：文件不存在不报错
        let _ = tokio::fs::remove_file(self.root.join(key)).await;
        Ok(())
    }

    fn kind(&self) -> &'static str {
        "local"
    }
}

/// 工厂：按配置选择适配器。云厂商（s3/oss/cos/minio）目前为配置位，
/// 未落地适配器时回退本地磁盘 + WARN。接入真实云存储时在此增 match 分支即可。
pub fn build_store(cfg: &StorageConfig) -> Arc<dyn FileStore> {
    match cfg.kind.as_str() {
        "local" => Arc::new(LocalFileStore::new(&cfg.local_root)),
        other => {
            tracing::warn!(
                "storage.kind={other} 暂未实现适配器，回退本地磁盘({})。接入云存储后在 build_store 增分支。",
                cfg.local_root
            );
            Arc::new(LocalFileStore::new(&cfg.local_root))
        }
    }
}

// ───────────────────────── 路由 / State ─────────────────────────

#[derive(Clone)]
pub struct FileState {
    pub pool: DbPool,
    pub store: Arc<dyn FileStore>,
    pub max_size_mb: u64,
}

/// 挂到 /api/v1/files/* 下。
pub fn attachment_router(pool: DbPool, store: Arc<dyn FileStore>, max_size_mb: u64) -> Router {
    let max_bytes = (max_size_mb.max(1) as usize) * 1024 * 1024;
    Router::new()
        .route("/", post(upload).get(list))
        .route("/:id", get(download).delete(delete_attachment))
        .route("/:id/download", get(download))
        // 公开只读：品牌图片（Logo/登录背景）内联返回，供公开登录页 <img> 直接取（无 token）。
        // 与 /:id 不冲突：matchit 静态段 "branding" 优先于参数段 :id。
        .route("/branding/:id", get(view_branding))
        // 单挂大 body 上限（默认 axum DefaultBodyLimit=2MB 会拦截稍大文件）
        .layer(DefaultBodyLimit::max(max_bytes))
        .with_state(FileState {
            pool,
            store,
            max_size_mb,
        })
}

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct AttachmentRow {
    pub id: i64,
    pub biz_type: String,
    pub biz_id: Option<String>,
    pub file_name: String,
    pub mime: Option<String>,
    pub size: i64,
    pub storage_kind: String,
    pub uploaded_by: i64,
    pub created_at: String,
    #[serde(skip_serializing)]
    pub storage_key: String,
}

const ATTACH_COLS: &str = "id, biz_type, biz_id, file_name, mime, size, storage_kind, uploaded_by, created_at, storage_key";

/// 仅保留字母数字/下划线/连字符，用于磁盘路径分段（biz_type、扩展名），杜绝路径穿越。
fn sanitize_seg(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

/// RFC5987 文件名百分号编码（Content-Disposition filename*），兼容中文/特殊字符。
fn pct_encode(s: &str) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// 按文件头魔数判定是否为受支持的栅格图片。用于 branding 上传二次校验：
/// 防止"声明 Content-Type: image/png 实为 SVG/HTML"绕过 mime 白名单（纵深防御，安全审查）。
fn is_raster_image(d: &[u8]) -> bool {
    d.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) // PNG
        || d.starts_with(&[0xFF, 0xD8, 0xFF]) // JPEG
        || d.starts_with(b"GIF87a")
        || d.starts_with(b"GIF89a")
        || (d.len() >= 12 && &d[0..4] == b"RIFF" && &d[8..12] == b"WEBP") // WEBP
        || d.starts_with(b"BM") // BMP
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadQuery {
    pub biz_type: Option<String>,
    pub biz_id: Option<String>,
}

async fn upload(
    State(st): State<FileState>,
    u: AuthUser,
    Query(q): Query<UploadQuery>,
    mut mp: Multipart,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "file.upload").await?;
    let biz_type = sanitize_seg(&q.biz_type.unwrap_or_else(|| "misc".into()));
    if biz_type.is_empty() {
        return Err(AppError::BadRequest("bizType 非法".into()));
    }
    // 品牌图片（Logo/登录背景）经公开端点免登可读，故上传门槛对齐品牌配置写权限，
    // 防止仅持 file.upload 的普通员工在公司域名下托管公开内容（安全审查 Medium）。
    if biz_type == "branding" {
        oa_org::ensure_perm(&st.pool, u.user_id, "system.config.edit").await?;
    }

    let mut file_name = String::new();
    let mut mime: Option<String> = None;
    let mut data: Vec<u8> = Vec::new();
    while let Some(field) = mp
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("解析上传表单失败: {e}")))?
    {
        if field.name() == Some("file") {
            file_name = field.file_name().unwrap_or("unnamed").to_string();
            mime = field.content_type().map(|s| s.to_string());
            data = field
                .bytes()
                .await
                .map_err(|e| AppError::BadRequest(format!("读取文件内容失败: {e}")))?
                .to_vec();
        }
    }
    if data.is_empty() {
        return Err(AppError::BadRequest(
            "未收到文件（multipart 字段名应为 file）".into(),
        ));
    }
    let max = (st.max_size_mb.max(1) as usize) * 1024 * 1024;
    if data.len() > max {
        return Err(AppError::BadRequest(format!(
            "文件超过上限 {}MB",
            st.max_size_mb
        )));
    }
    // 品牌图片公开内联返回，按文件头二次校验真为栅格图（堵住声明 image/* 实为 SVG/HTML 的伪装）。
    if biz_type == "branding" && !is_raster_image(&data) {
        return Err(AppError::BadRequest(
            "品牌图片仅支持 PNG / JPEG / GIF / WEBP / BMP".into(),
        ));
    }

    // 磁盘 key 仅用 uuid + 扩展名，原始名仅存 DB，杜绝路径穿越
    let ext = sanitize_seg(
        FsPath::new(&file_name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("bin"),
    );
    let ext = if ext.is_empty() {
        "bin".to_string()
    } else {
        ext
    };
    let key = format!("{biz_type}/{}.{ext}", uuid::Uuid::new_v4().simple());
    st.store.put(&key, &data).await?;

    let size = data.len() as i64;
    let id = oa_infra::insert_returning_id!(
        &st.pool,
        "INSERT INTO sys_attachment(biz_type, biz_id, file_name, mime, size, storage_key, storage_kind, uploaded_by)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        &biz_type,
        &q.biz_id,
        &file_name,
        &mime,
        size,
        &key,
        st.store.kind(),
        u.user_id,
    )?;

    Ok(ApiResponse::ok(serde_json::json!({
        "id": id,
        "fileName": file_name,
        "size": size,
        "mime": mime,
        "downloadUrl": format!("/api/v1/files/{id}/download"),
    })))
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListQuery {
    pub biz_type: String,
    pub biz_id: Option<String>,
}

async fn list(
    State(st): State<FileState>,
    _u: AuthUser,
    Query(q): Query<ListQuery>,
) -> AppResult<ApiResponse<Vec<AttachmentRow>>> {
    let rows = if let Some(bid) = q.biz_id.filter(|s| !s.is_empty()) {
        sqlx::query_as::<_, AttachmentRow>(&format!(
            "SELECT {ATTACH_COLS} FROM sys_attachment WHERE biz_type = ? AND biz_id = ? ORDER BY id DESC"
        ))
        .bind(&q.biz_type)
        .bind(&bid)
        .fetch_all(&st.pool)
        .await?
    } else {
        sqlx::query_as::<_, AttachmentRow>(&format!(
            "SELECT {ATTACH_COLS} FROM sys_attachment WHERE biz_type = ? ORDER BY id DESC"
        ))
        .bind(&q.biz_type)
        .fetch_all(&st.pool)
        .await?
    };
    Ok(ApiResponse::ok(rows))
}

async fn download(
    State(st): State<FileState>,
    _u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Response> {
    let row = sqlx::query_as::<_, AttachmentRow>(&format!(
        "SELECT {ATTACH_COLS} FROM sys_attachment WHERE id = ?"
    ))
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("附件不存在".into()))?;

    let bytes = st.store.get(&row.storage_key).await?;
    let mime = row
        .mime
        .clone()
        .unwrap_or_else(|| "application/octet-stream".into());
    let cd = format!(
        "attachment; filename*=UTF-8''{}",
        pct_encode(&row.file_name)
    );
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CONTENT_DISPOSITION, cd)
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("构造下载响应失败: {e}")))
}

/// 公开只读：仅服务 `biz_type='branding'` 且为图片的附件，**内联**返回（不强制下载、无需登录），
/// 供登录页 / 侧边栏 `<img>` 与 CSS 背景直接取。三重安全闸：
/// ① 限定 `biz_type='branding'`（非品牌附件一律 NotFound，杜绝越权读公文/用印件）；
/// ② 仅放行 `mime` 为 `image/*`；③ 不回 Content-Disposition（仅图片字节 + 缓存）。
async fn view_branding(State(st): State<FileState>, Path(id): Path<i64>) -> AppResult<Response> {
    let row = sqlx::query_as::<_, AttachmentRow>(&format!(
        "SELECT {ATTACH_COLS} FROM sys_attachment WHERE id = ? AND biz_type = 'branding'"
    ))
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    .ok_or_else(|| AppError::NotFound("品牌图片不存在".into()))?;

    // 仅放行栅格图片类型；明确排除 image/svg+xml（SVG 可内嵌 <script>/javascript: →
    // 经公开端点内联返回会形成存储型 XSS）。安全审查 High。
    let mime = row.mime.clone().unwrap_or_default();
    let allowed = matches!(
        mime.as_str(),
        "image/png"
            | "image/jpeg"
            | "image/jpg"
            | "image/gif"
            | "image/webp"
            | "image/bmp"
            | "image/x-icon"
            | "image/vnd.microsoft.icon"
    );
    if !allowed {
        return Err(AppError::NotFound("品牌图片不存在".into()));
    }
    let bytes = st.store.get(&row.storage_key).await?;
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        // 短缓存 + 强制重验证：缩小"删图后旧内容仍被缓存"的窗口（安全审查 Medium）。
        .header(
            header::CACHE_CONTROL,
            "public, max-age=3600, must-revalidate",
        )
        .body(Body::from(bytes))
        .map_err(|e| AppError::Internal(format!("构造图片响应失败: {e}")))
}

async fn delete_attachment(
    State(st): State<FileState>,
    u: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<ApiResponse<serde_json::Value>> {
    oa_org::ensure_perm(&st.pool, u.user_id, "file.upload").await?;
    if let Some(row) = sqlx::query_as::<_, AttachmentRow>(&format!(
        "SELECT {ATTACH_COLS} FROM sys_attachment WHERE id = ?"
    ))
    .bind(id)
    .fetch_optional(&st.pool)
    .await?
    {
        let _ = st.store.delete(&row.storage_key).await;
        sqlx::query("DELETE FROM sys_attachment WHERE id = ?")
            .bind(id)
            .execute(&st.pool)
            .await?;
    }
    Ok(ApiResponse::ok(serde_json::json!({ "deleted": true })))
}
