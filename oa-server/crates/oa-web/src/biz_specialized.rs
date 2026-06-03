//! 8 条 Top-10 流程的 typed 专用业务查询端点（W6 业务回写闭环收尾）。
//! 数据由 outbox_consumer::write_specialized 在 flow.approved 时写入各 biz_*_record 表。
//! 通过 macro 批量生成「结构体 + 列表 handler」，避免重复样板。
use axum::{
    extract::{Query, State},
    routing::get,
    Router,
};
use oa_auth::AuthUser;
use oa_common::{ApiResponse, AppResult};
use oa_infra::DbPool;
use serde::Deserialize;

#[derive(Clone)]
pub struct SpecState {
    pub pool: DbPool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecQuery {
    /// mine = 我的（按当前 user_id）/ all = 全部
    #[serde(default)]
    pub scope: Option<String>,
    pub limit: Option<i64>,
}

/// 生成一个 typed 专用业务记录的「行结构体 + 列表 handler」。
/// sqlx FromRow 按列名匹配，故 `SELECT *` 即可（多余列被忽略）。
macro_rules! biz_endpoint {
    ($struct:ident, $handler:ident, $table:literal, { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, serde::Serialize, sqlx::FromRow)]
        #[serde(rename_all = "camelCase")]
        pub struct $struct {
            pub id: i64,
            pub instance_id: String,
            pub business_key: Option<String>,
            pub applicant_id: Option<i64>,
            pub applicant_username: Option<String>,
            $(pub $field: $ty,)*
            pub outcome: Option<String>,
            pub approved_at: String,
        }

        async fn $handler(
            State(st): State<SpecState>,
            user: AuthUser,
            Query(q): Query<SpecQuery>,
        ) -> AppResult<ApiResponse<Vec<$struct>>> {
            let limit = q.limit.unwrap_or(50).clamp(1, 500);
            let mine = q.scope.as_deref().unwrap_or("mine") != "all";
            let rows = if mine {
                sqlx::query_as::<_, $struct>(concat!(
                    "SELECT * FROM ", $table, " WHERE applicant_id = ? ORDER BY id DESC LIMIT ?"
                ))
                .bind(user.user_id)
                .bind(limit)
                .fetch_all(&st.pool)
                .await?
            } else {
                sqlx::query_as::<_, $struct>(concat!(
                    "SELECT * FROM ", $table, " ORDER BY id DESC LIMIT ?"
                ))
                .bind(limit)
                .fetch_all(&st.pool)
                .await?
            };
            Ok(ApiResponse::ok(rows))
        }
    };
}

biz_endpoint!(TripRow, list_trips, "biz_trip_record", {
    destination: Option<String>, start_date: Option<String>, end_date: Option<String>,
    abroad: Option<i64>, reason: Option<String>,
});
biz_endpoint!(SealRow, list_seals, "biz_seal_record", {
    seal_type: Option<String>, file_name: Option<String>, copies: Option<i64>, reason: Option<String>,
});
biz_endpoint!(VehicleRow, list_vehicles, "biz_vehicle_record", {
    use_date: Option<String>, destination: Option<String>, passengers: Option<i64>, reason: Option<String>,
});
biz_endpoint!(EntryRow, list_entries, "biz_entry_record", {
    candidate_name: Option<String>, dept: Option<String>, position: Option<String>, entry_date: Option<String>,
});
biz_endpoint!(ResignationRow, list_resignations, "biz_resignation_record", {
    last_date: Option<String>, reason: Option<String>, handover: Option<String>,
});
biz_endpoint!(ContractRow, list_contracts, "biz_contract_record", {
    contract_name: Option<String>, party: Option<String>, amount: Option<f64>,
    start_date: Option<String>, end_date: Option<String>,
});
biz_endpoint!(OutdocRow, list_outdocs, "biz_outdoc_record", {
    title: Option<String>, doc_type: Option<String>, content: Option<String>,
});
biz_endpoint!(SupplyRow, list_supplies, "biz_supply_record", {
    item_name: Option<String>, qty: Option<i64>, reason: Option<String>,
});

/// 挂到 /biz 下：/biz/trips /seals /vehicles /entries /resignations /contracts /outdocs /supplies
pub fn spec_router(pool: DbPool) -> Router {
    Router::new()
        .route("/trips", get(list_trips))
        .route("/seals", get(list_seals))
        .route("/vehicles", get(list_vehicles))
        .route("/entries", get(list_entries))
        .route("/resignations", get(list_resignations))
        .route("/contracts", get(list_contracts))
        .route("/outdocs", get(list_outdocs))
        .route("/supplies", get(list_supplies))
        .with_state(SpecState { pool })
}
