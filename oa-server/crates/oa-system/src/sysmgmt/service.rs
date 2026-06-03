//! 字典 / 参数 / 日志 业务层
use oa_common::{AppError, AppResult, PageResult};
use oa_infra::DbPool;

use crate::entity::LogOpRow;
use crate::sysmgmt::dto::{
    ConfigCreateReq, ConfigUpdateReq, DictCreateReq, DictItemCreateReq, DictItemUpdateReq,
    DictUpdateReq, LogSearchReq,
};
use crate::sysmgmt::entity::{ConfigRow, DictItemRow, DictRow, HolidayRow};
use crate::sysmgmt::repo::{self, LogFilter};

/// item1 一键初始化的品牌默认值（与迁移 seed 一致）。
const BRAND_DEFAULTS: &[(&str, &str)] = &[
    ("sys.brand.copyright", "© 2026 天行集团 · 云泽OA"),
    ("sys.office.time", "09:00-18:00"),
    ("sys.office.timezone", "Asia/Shanghai"),
    ("sys.i18n.locales", "zh-CN,en"),
];

#[derive(Clone)]
pub struct SysMgmtService {
    pool: DbPool,
}

impl SysMgmtService {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// 暴露连接池给 handler 做 RBAC 写守卫（`oa_org::ensure_perm`）。
    pub fn pool(&self) -> &DbPool {
        &self.pool
    }

    // ───────── 字典类型 ─────────

    pub async fn list_dicts(
        &self,
        keyword: Option<&str>,
        status: Option<i64>,
    ) -> AppResult<Vec<DictRow>> {
        repo::list_dicts(&self.pool, keyword, status).await
    }

    pub async fn create_dict(&self, req: DictCreateReq) -> AppResult<DictRow> {
        if repo::find_dict_by_code(&self.pool, &req.dict_code)
            .await?
            .is_some()
        {
            return Err(AppError::Business(format!(
                "字典编码 {} 已存在",
                req.dict_code
            )));
        }
        let id = repo::insert_dict(
            &self.pool,
            &req.dict_code,
            &req.dict_name,
            req.status.unwrap_or(1),
            req.remark.as_deref(),
        )
        .await?;
        repo::find_dict_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::Internal("字典创建后读取失败".into()))
    }

    pub async fn update_dict(&self, id: i64, req: DictUpdateReq) -> AppResult<DictRow> {
        repo::update_dict(
            &self.pool,
            id,
            req.dict_name.as_deref(),
            req.status,
            req.remark.as_deref(),
        )
        .await?;
        repo::find_dict_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("字典 {id} 不存在")))
    }

    pub async fn delete_dict(&self, id: i64) -> AppResult<()> {
        repo::soft_delete_dict(&self.pool, id).await
    }

    // ───────── 字典明细项 ─────────

    pub async fn list_dict_items(&self, dict_code: &str) -> AppResult<Vec<DictItemRow>> {
        repo::list_dict_items(&self.pool, dict_code).await
    }

    pub async fn create_dict_item(
        &self,
        dict_code: &str,
        req: DictItemCreateReq,
    ) -> AppResult<DictItemRow> {
        // 校验字典类型存在
        repo::find_dict_by_code(&self.pool, dict_code)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("字典编码 {dict_code} 不存在")))?;
        let id = repo::insert_dict_item(
            &self.pool,
            dict_code,
            &req.item_label,
            &req.item_value,
            req.sort_no.unwrap_or(0),
            req.status.unwrap_or(1),
            req.remark.as_deref(),
        )
        .await?;
        repo::find_dict_item_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::Internal("字典项创建后读取失败".into()))
    }

    pub async fn update_dict_item(
        &self,
        id: i64,
        req: DictItemUpdateReq,
    ) -> AppResult<DictItemRow> {
        repo::update_dict_item(
            &self.pool,
            id,
            req.item_label.as_deref(),
            req.item_value.as_deref(),
            req.sort_no,
            req.status,
            req.remark.as_deref(),
        )
        .await?;
        repo::find_dict_item_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("字典项 {id} 不存在")))
    }

    pub async fn delete_dict_item(&self, id: i64) -> AppResult<()> {
        repo::delete_dict_item(&self.pool, id).await
    }

    // ───────── 系统参数 ─────────

    pub async fn list_configs(&self, keyword: Option<&str>) -> AppResult<Vec<ConfigRow>> {
        repo::list_configs(&self.pool, keyword).await
    }

    pub async fn get_config_by_key(&self, key: &str) -> AppResult<ConfigRow> {
        repo::find_config_by_key(&self.pool, key)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("参数 {key} 不存在")))
    }

    pub async fn create_config(&self, req: ConfigCreateReq) -> AppResult<ConfigRow> {
        if repo::find_config_by_key(&self.pool, &req.config_key)
            .await?
            .is_some()
        {
            return Err(AppError::Business(format!(
                "参数键 {} 已存在",
                req.config_key
            )));
        }
        let id = repo::insert_config(
            &self.pool,
            &req.config_key,
            &req.config_name,
            req.config_value.as_deref(),
            req.remark.as_deref(),
        )
        .await?;
        repo::find_config_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::Internal("参数创建后读取失败".into()))
    }

    pub async fn update_config(&self, id: i64, req: ConfigUpdateReq) -> AppResult<ConfigRow> {
        repo::update_config(
            &self.pool,
            id,
            req.config_name.as_deref(),
            req.config_value.as_deref(),
            req.remark.as_deref(),
        )
        .await?;
        repo::find_config_by_id(&self.pool, id)
            .await?
            .ok_or_else(|| AppError::NotFound(format!("参数 {id} 不存在")))
    }

    pub async fn delete_config(&self, id: i64) -> AppResult<()> {
        repo::soft_delete_config(&self.pool, id).await
    }

    // ───────── 品牌 / 节假日（item1）─────────

    /// 公开品牌配置（key→value 映射）。
    pub async fn brand_config(&self) -> AppResult<serde_json::Value> {
        let mut m = serde_json::Map::new();
        for (k, v) in repo::brand_config(&self.pool).await? {
            m.insert(k, serde_json::Value::String(v.unwrap_or_default()));
        }
        Ok(serde_json::Value::Object(m))
    }

    /// 批量按 key 改参数值（批量修改）。
    pub async fn batch_update_configs(&self, items: Vec<(String, String)>) -> AppResult<u64> {
        repo::batch_update_config(&self.pool, &items).await
    }

    /// 一键初始化品牌默认参数。
    pub async fn init_brand_defaults(&self) -> AppResult<u64> {
        let items: Vec<(String, String)> = BRAND_DEFAULTS
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        repo::batch_update_config(&self.pool, &items).await
    }

    pub async fn list_holidays(&self) -> AppResult<Vec<HolidayRow>> {
        repo::list_holidays(&self.pool).await
    }

    pub async fn create_holiday(&self, date: &str, name: &str, kind: &str) -> AppResult<i64> {
        if date.trim().is_empty() || name.trim().is_empty() {
            return Err(AppError::BadRequest("日期/名称必填".into()));
        }
        repo::insert_holiday(&self.pool, date, name, kind).await
    }

    pub async fn delete_holiday(&self, id: i64) -> AppResult<()> {
        repo::delete_holiday(&self.pool, id).await
    }

    // ───────── 操作日志 ─────────

    pub async fn search_logs(&self, req: LogSearchReq) -> AppResult<PageResult<LogOpRow>> {
        let f = LogFilter {
            operator: req.operator,
            module: req.module,
            keyword: req.keyword,
            start_at: req.start_at,
            end_at: req.end_at,
        };
        let page_no = req.page_no.unwrap_or(1).max(1);
        let page_size = req.page_size.unwrap_or(20).clamp(1, 200);
        let offset = (page_no - 1) * page_size;

        let total = repo::count_logs(&self.pool, &f).await?;
        let rows = repo::search_logs(&self.pool, &f, offset, page_size).await?;
        Ok(PageResult::new(page_no, page_size, total as u64, rows))
    }
}
