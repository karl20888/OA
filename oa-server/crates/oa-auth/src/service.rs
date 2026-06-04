use std::collections::HashMap;

use oa_common::{AppError, AppResult, PasswordPolicy};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use validator::Validate;

use crate::{password, JwtTokenProvider};

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct LoginRequest {
    #[validate(length(min = 2, max = 64))]
    pub username: String,
    #[validate(length(min = 6, max = 128))]
    pub password: String,
    /// 验证码用户输入（仅当 `sys.login.captcha` 开启时校验）
    pub captcha: Option<String>,
    /// `/auth/captcha` 下发的无状态验证码 token（serde: captchaToken）
    pub captcha_token: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserInfo {
    pub id: String,
    pub username: String,
    pub nickname: String,
    pub avatar_url: Option<String>,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub user: UserInfo,
}

/// `/auth/captcha` 响应：开关关闭时仅 `enabled=false`；开启时附带 token 与 SVG。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CaptchaResponse {
    pub enabled: bool,
    /// 无状态验证码 token（登录时回传）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
    /// 原始 SVG 字符串；前端包成 data URI 用 `<img>` 加载（隔离脚本执行）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub svg: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct RefreshRequest {
    #[validate(length(min = 1))]
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefreshResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

/// 当前登录用户自助修改资料的请求体（仅允许本人可改的安全字段）。
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ProfileUpdateReq {
    #[validate(length(min = 1, max = 64))]
    pub nickname: Option<String>,
    #[validate(length(max = 64))]
    pub real_name: Option<String>,
    #[validate(length(max = 20))]
    pub mobile: Option<String>,
    #[validate(email)]
    pub email: Option<String>,
    pub gender: Option<i64>,
    #[validate(length(max = 512))]
    pub avatar_url: Option<String>,
}

/// 修改密码请求体。
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct ChangePasswordReq {
    #[validate(length(min = 1))]
    pub old_password: String,
    // 长度/复杂度交由 PasswordPolicy（系统参数 sys.password.*）在 service 层统一校验；
    // 此处仅保留非空与超长上限（防 argon2 异常）。
    #[validate(length(min = 1, max = 128))]
    pub new_password: String,
}

/// 个人资料响应体（看自己的资料，手机号不脱敏）。
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDTO {
    pub id: String,
    pub username: String,
    pub nickname: String,
    pub real_name: Option<String>,
    pub mobile: Option<String>,
    pub email: Option<String>,
    pub gender: Option<i64>,
    pub avatar_url: Option<String>,
    pub dept_name: Option<String>,
    pub position_name: Option<String>,
    pub roles: Vec<String>,
    pub last_login_at: Option<String>,
    pub last_login_ip: Option<String>,
    pub created_at: String,
}

#[derive(Debug, sqlx::FromRow)]
struct ProfileRow {
    id: i64,
    username: String,
    nickname: String,
    real_name: Option<String>,
    mobile: Option<String>,
    email: Option<String>,
    gender: Option<i64>,
    avatar_url: Option<String>,
    dept_name: Option<String>,
    position_name: Option<String>,
    last_login_at: Option<String>,
    last_login_ip: Option<String>,
    created_at: String,
}

/// 偏好默认值（首次无行时返回）。
fn default_prefs() -> Value {
    json!({
        "theme": "light",
        "language": "zh-CN",
        "sidebarCollapsed": false,
        "pageSize": 20,
        "notifyEnabled": true
    })
}

/// 从系统参数 `sys.password.*` 读取并构造密码复杂度策略（P1-B）。
/// 放在 oa-auth（oa-system 的依赖）以便「改密 / 用户新建 / 重置密码」三处复用，零重复。
pub async fn load_password_policy(pool: &DbPool) -> AppResult<PasswordPolicy> {
    let rows: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT config_key, config_value FROM sys_config
         WHERE deleted_at IS NULL AND config_key LIKE 'sys.password.%'",
    )
    .fetch_all(pool)
    .await?;
    let map: HashMap<String, String> = rows
        .into_iter()
        .filter_map(|(k, v)| v.map(|vv| (k, vv)))
        .collect();
    Ok(PasswordPolicy::from_map(&map))
}

#[derive(Clone)]
pub struct AuthService {
    jwt: JwtTokenProvider,
    pool: DbPool,
    access_hours: i64,
}

#[derive(Debug, sqlx::FromRow)]
struct LoginUserRow {
    id: i64,
    username: String,
    nickname: String,
    avatar_url: Option<String>,
    password_hash: String,
    status: i64,
    is_admin: i64,
    token_version: i64,
    pwd_failed_cnt: i64,
    /// 由 SQL CASE 计算：当前是否处于锁定中（1 锁定 / 0 正常）
    locked: i64,
    /// 由 SQL CASE 计算：账号是否已过有效期（1 过期 / 0 正常）
    expired: i64,
}

impl AuthService {
    pub fn new(jwt: JwtTokenProvider, pool: DbPool, access_hours: i64) -> Self {
        Self {
            jwt,
            pool,
            access_hours,
        }
    }

    /// 连续登录失败达此次数即锁定账号
    const MAX_LOGIN_FAILS: i64 = 5;
    /// 锁定时长（分钟）
    const LOCK_MINUTES: i64 = 30;

    /// 读取「登录验证码」开关（`sys.login.captcha`，值 "1" 为开）。
    async fn captcha_enabled(&self) -> bool {
        let row: Option<(Option<String>,)> = sqlx::query_as(
            "SELECT config_value FROM sys_config
             WHERE config_key = 'sys.login.captcha' AND deleted_at IS NULL",
        )
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten();
        matches!(row, Some((Some(v),)) if v == "1")
    }

    /// 签发验证码：开关关闭返回 `enabled=false`；开启则生成 SVG + 无状态 token。
    pub async fn issue_captcha(&self) -> AppResult<CaptchaResponse> {
        if !self.captcha_enabled().await {
            return Ok(CaptchaResponse {
                enabled: false,
                token: None,
                svg: None,
            });
        }
        let (code, svg) = crate::captcha::generate();
        let token = self
            .jwt
            .sign_captcha(&code)
            .map_err(|e| AppError::Internal(format!("sign captcha: {e}")))?;
        Ok(CaptchaResponse {
            enabled: true,
            token: Some(token),
            svg: Some(svg),
        })
    }

    pub async fn login(&self, req: LoginRequest) -> AppResult<LoginResponse> {
        // 验证码闸门：开关开启时置于一切校验之前，挡住无验证码的撞库尝试。
        if self.captcha_enabled().await {
            let token = req.captcha_token.as_deref().unwrap_or("");
            let input = req.captcha.as_deref().unwrap_or("");
            if token.is_empty() || input.is_empty() {
                return Err(AppError::Business("请输入验证码".into()));
            }
            match self.jwt.verify_captcha(token, input) {
                Ok(true) => {}
                Ok(false) => return Err(AppError::Business("验证码错误".into())),
                Err(_) => return Err(AppError::Business("验证码已过期，请刷新".into())),
            }
        }

        let row: Option<LoginUserRow> = sqlx::query_as(&format!(
            "SELECT id, username, nickname, avatar_url, password_hash, status, is_admin,
                    token_version, pwd_failed_cnt,
                    CASE WHEN locked_until IS NOT NULL AND locked_until > {now}
                         THEN 1 ELSE 0 END AS locked,
                    CASE WHEN expire_date IS NOT NULL AND expire_date != '' AND expire_date < {today}
                         THEN 1 ELSE 0 END AS expired
             FROM sys_user
             WHERE username = ? AND deleted_at IS NULL",
            now = oa_infra::dialect::NOW,
            today = oa_infra::dialect::TODAY
        ))
        .bind(&req.username)
        .fetch_optional(&self.pool)
        .await?;

        let row = match row {
            Some(r) => r,
            None => {
                self.log_login(None, &req.username, false, "not_found")
                    .await;
                return Err(AppError::Business("用户名或密码错误".into()));
            }
        };

        // 锁定中：直接拒绝（不泄露密码是否正确）
        if row.locked == 1 {
            self.log_login(Some(row.id), &row.username, false, "locked")
                .await;
            return Err(AppError::Business(format!(
                "账号已锁定，请 {} 分钟后再试",
                Self::LOCK_MINUTES
            )));
        }

        if row.status != 1 {
            self.log_login(Some(row.id), &row.username, false, "disabled")
                .await;
            return Err(AppError::Business("账号已禁用或离职".into()));
        }

        // 账号有效期校验（P1-B）：expire_date 早于今天则拒绝登录
        if row.expired == 1 {
            self.log_login(Some(row.id), &row.username, false, "expired")
                .await;
            return Err(AppError::Business("账号已过有效期，请联系管理员".into()));
        }

        // argon2 校验是 CPU 密集(内存硬)操作,直接在 async 任务里跑会阻塞 tokio 工作线程,
        // 高并发登录时拖垮整个运行时(实测 50 并发 P95 达十余秒)。用 spawn_blocking 卸载到
        // 阻塞线程池,让 async 执行器继续处理其它请求与 DB IO。
        let pwd = req.password.clone();
        let stored = row.password_hash.clone();
        let pwd_ok = tokio::task::spawn_blocking(move || password::verify(&pwd, &stored))
            .await
            .unwrap_or(false);
        if !pwd_ok {
            // 失败计数 +1，达阈值则锁定
            let new_cnt = row.pwd_failed_cnt + 1;
            if new_cnt >= Self::MAX_LOGIN_FAILS {
                let _ = sqlx::query(&format!(
                    "UPDATE sys_user SET pwd_failed_cnt = ?,
                        locked_until = {lock_until}
                     WHERE id = ?",
                    lock_until = oa_infra::dialect::now_minutes(Self::LOCK_MINUTES)
                ))
                .bind(new_cnt)
                .bind(row.id)
                .execute(&self.pool)
                .await;
            } else {
                let _ = sqlx::query("UPDATE sys_user SET pwd_failed_cnt = ? WHERE id = ?")
                    .bind(new_cnt)
                    .bind(row.id)
                    .execute(&self.pool)
                    .await;
            }
            self.log_login(Some(row.id), &row.username, false, "bad_password")
                .await;
            return Err(AppError::Business("用户名或密码错误".into()));
        }

        // 加载角色
        let roles: Vec<(String,)> = sqlx::query_as(
            "SELECT role_code FROM sys_user_role WHERE user_id = ? ORDER BY role_code",
        )
        .bind(row.id)
        .fetch_all(&self.pool)
        .await?;
        let roles: Vec<String> = roles.into_iter().map(|(r,)| r).collect();

        let access = self
            .jwt
            .sign_access(row.id, &row.username, row.token_version)
            .map_err(|e| AppError::Internal(format!("sign access: {e}")))?;
        let (refresh, refresh_jti) = self
            .jwt
            .sign_refresh_with_jti(row.id, &row.username, row.token_version)
            .map_err(|e| AppError::Internal(format!("sign refresh: {e}")))?;

        // 成功：一条 UPDATE 同时完成「清零失败计数 + 解锁 + 更新最后登录时间 + 记录 refresh_jti」。
        // 把 refresh_jti（一次性轮换锚点）并入既有成功更新，避免每次登录多一条串行写（dev SQLite 写串行化敏感）。
        sqlx::query(&format!(
            "UPDATE sys_user SET
                last_login_at = {now},
                pwd_failed_cnt = 0,
                locked_until = NULL,
                refresh_jti = ?
             WHERE id = ?",
            now = oa_infra::dialect::NOW
        ))
        .bind(&refresh_jti)
        .bind(row.id)
        .execute(&self.pool)
        .await?;
        self.log_login(Some(row.id), &row.username, true, "").await;

        let permissions = if row.is_admin == 1 {
            vec!["*".into()]
        } else {
            vec![]
        };

        Ok(LoginResponse {
            access_token: access,
            refresh_token: refresh,
            expires_in: self.access_hours * 3600,
            user: UserInfo {
                id: row.id.to_string(),
                username: row.username,
                nickname: row.nickname,
                avatar_url: row.avatar_url,
                roles,
                permissions,
            },
        })
    }

    /// 登出：递增该用户 token_version，使其名下所有已签发 token（access + refresh）立即失效。
    pub async fn logout(&self, user_id: i64) -> AppResult<()> {
        sqlx::query("UPDATE sys_user SET token_version = token_version + 1 WHERE id = ?")
            .bind(user_id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// 用 refresh token 换发新 access（同时轮换 refresh）。
    /// 校验：token 类型须为 Refresh；用户存在且 status==1；claims.tv == 库内 token_version。
    pub async fn refresh(&self, refresh_token: &str) -> AppResult<RefreshResponse> {
        let claims = self
            .jwt
            .verify(refresh_token)
            .map_err(|_| AppError::Unauthorized)?;
        if claims.typ != crate::TokenType::Refresh {
            return Err(AppError::Unauthorized);
        }

        let row: Option<(i64, i64, String, Option<String>)> = sqlx::query_as(
            "SELECT token_version, status, username, refresh_jti FROM sys_user
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(claims.uid)
        .fetch_optional(&self.pool)
        .await?;

        let (db_tv, status, username, db_refresh_jti) = row.ok_or(AppError::Unauthorized)?;
        if status != 1 || db_tv != claims.tv {
            return Err(AppError::Unauthorized);
        }
        // 一次性轮换 + 复用检测：来访 refresh 的 jti 必须等于库内「当前有效」jti。
        // 旧 refresh 一经轮换，其 jti 即与库内不符 → 拒绝（复用泄露的旧 token 被挡）。
        if db_refresh_jti.as_deref() != Some(claims.jti.as_str()) {
            return Err(AppError::Unauthorized);
        }

        let access = self
            .jwt
            .sign_access(claims.uid, &username, db_tv)
            .map_err(|e| AppError::Internal(format!("sign access: {e}")))?;
        let (new_refresh, new_jti) = self
            .jwt
            .sign_refresh_with_jti(claims.uid, &username, db_tv)
            .map_err(|e| AppError::Internal(format!("sign refresh: {e}")))?;

        // 轮换：把库内有效 jti 更新为新签发的，旧 refresh 自此作废
        sqlx::query("UPDATE sys_user SET refresh_jti = ? WHERE id = ?")
            .bind(&new_jti)
            .bind(claims.uid)
            .execute(&self.pool)
            .await?;

        Ok(RefreshResponse {
            access_token: access,
            refresh_token: new_refresh,
            expires_in: self.access_hours * 3600,
        })
    }

    // ───────────────────────── 个人资料自助 ─────────────────────────

    /// 读取当前登录用户自己的完整资料（手机号不脱敏——看自己有权）。
    pub async fn get_profile(&self, uid: i64) -> AppResult<ProfileDTO> {
        let row: Option<ProfileRow> = sqlx::query_as(
            "SELECT id, username, nickname, real_name, mobile, email, gender, avatar_url,
                    dept_name, position_name, last_login_at, last_login_ip, created_at
             FROM sys_user WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(uid)
        .fetch_optional(&self.pool)
        .await?;
        let row = row.ok_or(AppError::Unauthorized)?;

        let roles: Vec<(String,)> = sqlx::query_as(
            "SELECT role_code FROM sys_user_role WHERE user_id = ? ORDER BY role_code",
        )
        .bind(uid)
        .fetch_all(&self.pool)
        .await?;
        let roles = roles.into_iter().map(|(r,)| r).collect();

        Ok(ProfileDTO {
            id: row.id.to_string(),
            username: row.username,
            nickname: row.nickname,
            real_name: row.real_name,
            mobile: row.mobile,
            email: row.email,
            gender: row.gender,
            avatar_url: row.avatar_url,
            dept_name: row.dept_name,
            position_name: row.position_name,
            roles,
            last_login_at: row.last_login_at,
            last_login_ip: row.last_login_ip,
            created_at: row.created_at,
        })
    }

    /// 更新当前用户自己的资料（COALESCE：未传字段保持原值）。
    /// 防「读-改-存」污染：含 '*' 的 mobile 视为脱敏掩码串，丢弃不写库。
    pub async fn update_profile(&self, uid: i64, req: ProfileUpdateReq) -> AppResult<ProfileDTO> {
        let mobile = req.mobile.as_deref().filter(|m| !m.contains('*'));
        sqlx::query(&format!(
            "UPDATE sys_user SET
                nickname   = COALESCE(?, nickname),
                real_name  = COALESCE(?, real_name),
                mobile     = COALESCE(?, mobile),
                email      = COALESCE(?, email),
                gender     = COALESCE(?, gender),
                avatar_url = COALESCE(?, avatar_url),
                updated_at = {now},
                updated_by = ?
             WHERE id = ? AND deleted_at IS NULL",
            now = oa_infra::dialect::NOW
        ))
        .bind(req.nickname.as_deref())
        .bind(req.real_name.as_deref())
        .bind(mobile)
        .bind(req.email.as_deref())
        .bind(req.gender)
        .bind(req.avatar_url.as_deref())
        .bind(uid)
        .bind(uid)
        .execute(&self.pool)
        .await?;
        self.get_profile(uid).await
    }

    /// 修改密码：校验旧密码 → 写新 hash → token_version+1（吊销旧 token，含 refresh）。
    pub async fn change_password(&self, uid: i64, req: ChangePasswordReq) -> AppResult<()> {
        let stored: Option<(String,)> = sqlx::query_as(
            "SELECT password_hash FROM sys_user WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(uid)
        .fetch_optional(&self.pool)
        .await?;
        let (hash,) = stored.ok_or(AppError::Unauthorized)?;

        // argon2 校验是 CPU 密集操作，卸载到阻塞线程池，避免拖垮 tokio 运行时（同 login）。
        let old = req.old_password.clone();
        let ok = tokio::task::spawn_blocking(move || password::verify(&old, &hash))
            .await
            .unwrap_or(false);
        if !ok {
            return Err(AppError::Business("原密码错误".into()));
        }

        // 密码复杂度校验（系统参数 sys.password.*，可后台配置）
        let policy = load_password_policy(&self.pool).await?;
        policy
            .validate(&req.new_password)
            .map_err(AppError::Business)?;

        let new_hash = password::hash(&req.new_password)
            .map_err(|e| AppError::Internal(format!("password hash: {e}")))?;
        sqlx::query(&format!(
            "UPDATE sys_user SET
                password_hash = ?,
                pwd_failed_cnt = 0,
                pwd_changed_at = {now},
                token_version = token_version + 1,
                updated_at = {now},
                updated_by = ?
             WHERE id = ? AND deleted_at IS NULL",
            now = oa_infra::dialect::NOW
        ))
        .bind(&new_hash)
        .bind(uid)
        .bind(uid)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // ───────────────────────── 用户偏好 ─────────────────────────

    /// 读取当前用户偏好；无行则返回默认值。
    pub async fn get_prefs(&self, uid: i64) -> AppResult<Value> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT prefs FROM sys_user_preference WHERE user_id = ?")
                .bind(uid)
                .fetch_optional(&self.pool)
                .await?;
        Ok(match row {
            Some((s,)) => serde_json::from_str(&s).unwrap_or_else(|_| default_prefs()),
            None => default_prefs(),
        })
    }

    /// upsert 偏好：先 UPDATE，0 行再 INSERT（规避 SQLite/MySQL upsert 方言差异）。
    pub async fn update_prefs(&self, uid: i64, prefs: &Value) -> AppResult<Value> {
        let text = serde_json::to_string(prefs).map_err(|e| AppError::BadRequest(e.to_string()))?;
        let n = sqlx::query(&format!(
            "UPDATE sys_user_preference SET prefs = ?, updated_at = {now} WHERE user_id = ?",
            now = oa_infra::dialect::NOW
        ))
        .bind(&text)
        .bind(uid)
        .execute(&self.pool)
        .await?
        .rows_affected();
        if n == 0 {
            sqlx::query(&format!(
                "{ii} sys_user_preference (user_id, prefs) VALUES (?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(uid)
            .bind(&text)
            .execute(&self.pool)
            .await?;
        }
        self.get_prefs(uid).await
    }

    /// 记录登录审计（失败不阻断主流程，错误仅吞掉）
    async fn log_login(&self, user_id: Option<i64>, username: &str, ok: bool, reason: &str) {
        let _ = sqlx::query(
            "INSERT INTO sys_log_login(user_id, username, result, fail_reason)
             VALUES (?, ?, ?, ?)",
        )
        .bind(user_id)
        .bind(username)
        .bind(if ok { 1_i64 } else { 0_i64 })
        .bind(if ok { None } else { Some(reason) })
        .execute(&self.pool)
        .await;
    }
}
