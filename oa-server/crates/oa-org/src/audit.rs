//! 权限审计（item6）：角色授权 / 角色属性 / 用户角色分配的变更留痕 + 异常预警 + 查询。
//!
//! 埋点在 service 层（grant_role/update_role）与 oa-system 用户角色分配处；查询端点挂 org_router
//! 的 /perm-logs，守卫 `org.audit.read`。
use oa_common::AppResult;
use oa_infra::DbPool;
use serde::Serialize;
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct PermLogRow {
    pub id: i64,
    pub operator_id: i64,
    pub operator_name: Option<String>,
    pub change_type: String,
    pub target_type: String,
    pub target_id: String,
    pub before_val: Option<String>,
    pub after_val: Option<String>,
    pub is_alert: i64,
    pub created_at: String,
}

/// 异常预警判定：把 super_admin 授予用户视为高危（普通账号被提权）。
fn detect_alert(change_type: &str, after: &[String]) -> bool {
    change_type == "user_role_assign" && after.iter().any(|s| s == "super_admin")
}

/// 记录一条权限变更。before 可空（新建场景）；before/after 序列化为 JSON 数组文本。
#[allow(clippy::too_many_arguments)]
pub async fn log_perm_change(
    pool: &DbPool,
    operator_id: i64,
    operator_name: &str,
    change_type: &str,
    target_type: &str,
    target_id: &str,
    before: Option<&[String]>,
    after: &[String],
) -> AppResult<()> {
    let before_json = before.map(|b| serde_json::to_string(b).unwrap_or_default());
    let after_json = serde_json::to_string(after).unwrap_or_default();
    let is_alert: i64 = if detect_alert(change_type, after) {
        1
    } else {
        0
    };
    let op_name = (!operator_name.is_empty()).then_some(operator_name);
    sqlx::query(
        "INSERT INTO perm_change_log(operator_id, operator_name, change_type, target_type, target_id, before_val, after_val, is_alert)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(operator_id)
    .bind(op_name)
    .bind(change_type)
    .bind(target_type)
    .bind(target_id)
    .bind(before_json)
    .bind(after_json)
    .bind(is_alert)
    .execute(pool)
    .await?;
    Ok(())
}

/// 查询权限变更日志。target_type/target_id 可选过滤；only_alert=仅异常；limit 上限。
pub async fn list_perm_logs(
    pool: &DbPool,
    target_type: Option<&str>,
    target_id: Option<&str>,
    only_alert: bool,
    limit: i64,
) -> AppResult<Vec<PermLogRow>> {
    let cols = "id, operator_id, operator_name, change_type, target_type, target_id, before_val, after_val, is_alert, created_at";
    let mut sql = format!("SELECT {cols} FROM perm_change_log WHERE 1=1");
    if only_alert {
        sql.push_str(" AND is_alert = 1");
    }
    if target_type.is_some() {
        sql.push_str(" AND target_type = ?");
    }
    if target_id.is_some() {
        sql.push_str(" AND target_id = ?");
    }
    sql.push_str(" ORDER BY id DESC LIMIT ?");
    let mut q = sqlx::query_as::<_, PermLogRow>(&sql);
    if let Some(tt) = target_type {
        q = q.bind(tt);
    }
    if let Some(ti) = target_id {
        q = q.bind(ti);
    }
    q = q.bind(limit);
    Ok(q.fetch_all(pool).await?)
}
