//! /internal/v1/org/resolve — 供 Java 流程服务回调，解析候选人 user_id
use axum::{extract::State, routing::post, Json, Router};
use oa_common::{ApiResponse, AppResult};
use oa_infra::DbPool;
use serde::{Deserialize, Serialize};

#[derive(Clone)]
pub struct ResolveState {
    pub pool: DbPool,
}

pub fn resolve_router(state: ResolveState) -> Router {
    Router::new()
        .route("/resolve", post(resolve_candidate))
        .with_state(state)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveRequest {
    /// 解析类型：supervisor / dept_leader / role / position / user / top_leader
    pub kind: String,
    pub applicant_id: Option<i64>,
    pub r#ref: Option<String>,
    #[serde(default)]
    pub level: Option<i64>,
    /// 是否应用有效委托规则（替换 from→to）。默认 false 兼容旧调用。
    #[serde(default)]
    pub with_delegate: bool,
    /// 流程 key（与 with_delegate 配合：限定该 process_key 的委托）
    pub process_key: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveResponse {
    pub user_ids: Vec<i64>,
}

async fn resolve_candidate(
    State(state): State<ResolveState>,
    Json(req): Json<ResolveRequest>,
) -> AppResult<ApiResponse<ResolveResponse>> {
    tracing::info!(?req, "候选人解析");

    let users = match req.kind.as_str() {
        // 直接主管：同一部门内 is_admin=1 或 dept.leader_id；这里简化为部门 leader_id
        "supervisor" => resolve_supervisor(&state.pool, req.applicant_id).await?,
        // 部门负责人（与上同语义）
        "dept_leader" => resolve_supervisor(&state.pool, req.applicant_id).await?,
        // 顶级负责人（同公司 CEO / 第一个 is_admin）
        "top_leader" => resolve_top_leader(&state.pool, req.applicant_id).await?,
        // 角色 → 所有持该角色的用户
        "role" => {
            if let Some(code) = req.r#ref.as_deref() {
                resolve_role(&state.pool, code).await?
            } else {
                vec![]
            }
        }
        // 指定用户
        "user" => req
            .r#ref
            .as_deref()
            .and_then(|s| s.parse::<i64>().ok())
            .map(|v| vec![v])
            .unwrap_or_default(),
        // 岗位（暂未与用户绑定，回退到 super_admin）
        "position" => resolve_role(&state.pool, "super_admin").await?,
        _ => {
            tracing::warn!(kind = %req.kind, "未知候选人类型，回退到 super_admin");
            resolve_role(&state.pool, "super_admin").await?
        }
    };

    let mut user_ids = if users.is_empty() {
        // 兜底：永远至少返回一个 admin，避免流程卡住
        resolve_role(&state.pool, "super_admin").await?
    } else {
        users
    };

    // 委托替换（W4 后段）：若调用方明确要求，把 from_user 替换为有效委托 to_user
    if req.with_delegate {
        user_ids =
            crate::delegate::apply_delegations(&state.pool, user_ids, req.process_key.as_deref())
                .await?;
    }

    Ok(ApiResponse::ok(ResolveResponse { user_ids }))
}

async fn resolve_supervisor(pool: &DbPool, applicant_id: Option<i64>) -> AppResult<Vec<i64>> {
    let aid = match applicant_id {
        Some(x) => x,
        None => return Ok(vec![]),
    };
    // 1. 找申请人的 dept_id（user 不存在 → 空；user 存在但 dept_id NULL → 空）
    let row: Option<(Option<i64>,)> =
        sqlx::query_as("SELECT dept_id FROM sys_user WHERE id = ? AND deleted_at IS NULL")
            .bind(aid)
            .fetch_optional(pool)
            .await?;
    let dept_id = match row.and_then(|(d,)| d) {
        Some(d) => d,
        None => return Ok(vec![]),
    };
    // 2. 找部门的 leader_id；若无则向上爬一级
    let mut cur: Option<i64> = Some(dept_id);
    for _ in 0..6 {
        let Some(did) = cur else { break };
        let row: Option<(Option<i64>, Option<i64>)> = sqlx::query_as(
            "SELECT leader_id, parent_id FROM org_dept WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(did)
        .fetch_optional(pool)
        .await?;
        let Some((leader_id, parent_id)) = row else {
            break;
        };
        if let Some(lid) = leader_id {
            if lid != aid {
                return Ok(vec![lid]);
            }
        }
        cur = parent_id;
    }
    Ok(vec![])
}

async fn resolve_top_leader(pool: &DbPool, applicant_id: Option<i64>) -> AppResult<Vec<i64>> {
    // 同公司的 super_admin（简化：直接返 super_admin，applicant_id 暂未用）
    let _ = applicant_id;
    resolve_role(pool, "super_admin").await
}

async fn resolve_role(pool: &DbPool, role_code: &str) -> AppResult<Vec<i64>> {
    let rows: Vec<(i64,)> = sqlx::query_as(
        "SELECT u.id FROM sys_user u
         INNER JOIN sys_user_role ur ON u.id = ur.user_id
         WHERE ur.role_code = ? AND u.status = 1 AND u.deleted_at IS NULL",
    )
    .bind(role_code)
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().map(|(v,)| v).collect())
}
