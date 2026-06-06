//! Outbox 消费器：周期性扫 `flow_outbox` 中 status=0 的事件，
//! 归档到 `flow_event_log`，并把 outbox 状态置 1（已消费）。
//!
//! 这是 W6 业务回写的统一入口：业务模块订阅 flow_event_log（轮询 / 触发器 / 推送）
//! 即可按 instance_id / business_key 落业务回写。
use chrono::Utc;
use oa_infra::{DbPool, Notifier};
use serde_json::Value;
use std::time::Duration;

pub fn spawn(pool: DbPool, notifier: Notifier) {
    tokio::spawn(async move {
        // 初次延迟 3 秒，让 Java 端先把 outbox 推一波
        tokio::time::sleep(Duration::from_secs(3)).await;
        loop {
            if let Err(e) = consume_once(&pool, &notifier).await {
                tracing::warn!("[outbox-consumer] tick 失败: {e:?}");
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

/// 单条消费失败的死信阈值：retries 达到此值后置 status=2，不再阻塞队列。
const MAX_RETRIES: i64 = 5;

async fn consume_once(pool: &DbPool, notifier: &Notifier) -> sqlx::Result<()> {
    // 一次最多吃 100 条，按 id 升序
    let pending: Vec<(i64, String, String)> = sqlx::query_as(
        "SELECT id, routing_key, payload FROM flow_outbox
         WHERE status = 0
         ORDER BY id ASC
         LIMIT 100",
    )
    .fetch_all(pool)
    .await?;

    if pending.is_empty() {
        return Ok(());
    }

    let mut consumed = 0;
    let now = Utc::now().to_rfc3339();
    for (id, rk, payload_str) in pending {
        // 逐行隔离：单条失败只影响自己，不让一条「毒丸」回滚整批、永久堵住后续正常事件。
        match process_one(pool, id, &rk, &payload_str, &now, notifier).await {
            Ok(()) => consumed += 1,
            Err(e) => {
                let msg: String = format!("{e:?}").chars().take(500).collect();
                tracing::warn!(outbox_id = id, routing = %rk, "[outbox-consumer] 单条处理失败: {msg}");
                // 失败计数 +1：达阈值置 2（死信，不再重试），否则保持 0 下轮再试。
                // 注意 status 用 CASE 基于 retries+1 判定，与 retries 自增同语句原子完成。
                if let Err(ue) = sqlx::query(
                    "UPDATE flow_outbox
                     SET retries = retries + 1,
                         last_error = ?,
                         status = CASE WHEN retries + 1 >= ? THEN 2 ELSE 0 END
                     WHERE id = ?",
                )
                .bind(&msg)
                .bind(MAX_RETRIES)
                .bind(id)
                .execute(pool)
                .await
                {
                    tracing::error!(
                        outbox_id = id,
                        "[outbox-consumer] 记录失败计数也失败: {ue:?}"
                    );
                }
            }
        }
    }

    tracing::info!("[outbox-consumer] consumed {} events", consumed);
    Ok(())
}

/// 处理单条 outbox 事件：归档 + 置已消费 + 业务回写，全在一个事务内原子提交。
/// 返回 Err 时调用方负责失败计数；本函数内 tx 在 Err 路径自动回滚（Drop）。
async fn process_one(
    pool: &DbPool,
    id: i64,
    rk: &str,
    payload_str: &str,
    now: &str,
    notifier: &Notifier,
) -> sqlx::Result<()> {
    let v: Value = serde_json::from_str(payload_str).unwrap_or(Value::Null);
    let proc_key = v
        .get("processKey")
        .and_then(|x| x.as_str())
        .map(String::from);
    let biz_key = v
        .get("businessKey")
        .and_then(|x| x.as_str())
        .map(String::from);
    let inst_id = v
        .get("instanceId")
        .or_else(|| v.get("processInstanceId"))
        .and_then(|x| x.as_str())
        .map(String::from);
    let task_id = v.get("taskId").and_then(|x| x.as_str()).map(String::from);

    let mut tx = pool.begin().await?;
    sqlx::query(
        "INSERT INTO flow_event_log
            (outbox_id, routing_key, process_key, business_key, instance_id, task_id, payload)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(id)
    .bind(rk)
    .bind(&proc_key)
    .bind(&biz_key)
    .bind(&inst_id)
    .bind(&task_id)
    .bind(payload_str)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE flow_outbox
         SET status = 1, consumed_at = ?
         WHERE id = ?",
    )
    .bind(now)
    .bind(id)
    .execute(&mut *tx)
    .await?;

    // 业务路由分发：在同一事务中按 process_key 写业务表 + 站内通知，返回真正收到新通知的用户 id。
    let notified = dispatch_business(
        &mut tx,
        rk,
        proc_key.as_deref(),
        biz_key.as_deref(),
        inst_id.as_deref(),
        &v,
    )
    .await?;

    tx.commit().await?;

    // 提交后再推送实时事件：保证订阅端重算未读数时新行已落库（提交前推会数不到）。
    for uid in notified {
        notifier.notify_user(uid);
    }

    tracing::info!(outbox_id = id, routing = %rk, proc = ?proc_key, biz = ?biz_key,
        "[outbox-consumer] archived → flow_event_log");
    Ok(())
}

/// 业务事件分发：按 process_key + routing_key 路由到具体业务表。
/// 这里只示意 leave；扩展业务时增加分支即可。
async fn dispatch_business<'e>(
    tx: &mut oa_infra::DbTx<'e>,
    routing_key: &str,
    process_key: Option<&str>,
    business_key: Option<&str>,
    instance_id: Option<&str>,
    payload: &Value,
) -> sqlx::Result<Vec<i64>> {
    // 收集本次真正写入新站内信的收件人 user_id（INSERT OR IGNORE 命中去重则不计），
    // 供 process_one 在事务提交后触发 SSE 实时推送（铃铛角标即时刷新）。
    let mut notified: Vec<i64> = Vec::new();
    // 申请人「已提交」通知（item3 通知闭环）：flow.started 携带 applicantId/processKey。
    if routing_key == "flow.started" {
        let pk = payload
            .get("processKey")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let inst = payload.get("instanceId").and_then(|x| x.as_str());
        let applicant = payload.get("applicantId").and_then(|x| x.as_i64());
        if let (Some(uid), Some(iid)) = (applicant, inst) {
            let title = format!("您的{}申请已提交", pk_label(pk));
            let dedup = format!("started:{iid}:{uid}");
            let r = sqlx::query(&format!(
                "{ii} sys_notification (user_id, type, title, content, link, is_read, dedup_key)
                 VALUES (?, 'flow', ?, NULL, '/flow/started', 0, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(uid)
            .bind(&title)
            .bind(&dedup)
            .execute(&mut **tx)
            .await?;
            if r.rows_affected() > 0 {
                notified.push(uid);
            }
        }
        return Ok(notified);
    }
    // 待审批通知（item3 通知闭环）：flow.task.created 携带下一审批人 assignee（数字 user_id 字符串）
    // 及候选人 candidateUsers。dedup_key=task:{taskId}:{uid} 保证「至少一次」投递不重复。
    if routing_key == "flow.task.created" {
        let pk = payload
            .get("processKey")
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let task_id = payload.get("taskId").and_then(|x| x.as_str()).unwrap_or("");
        let biz = payload.get("businessKey").and_then(|x| x.as_str());
        let applicant = payload.get("applicantId").and_then(|x| x.as_i64());
        // 收件人：assignee（单值）+ candidateUsers（会签/候选组），去重限量。
        let mut recipients: Vec<i64> = Vec::new();
        if let Some(a) = payload
            .get("assignee")
            .and_then(|x| x.as_str())
            .and_then(|s| s.parse::<i64>().ok())
        {
            recipients.push(a);
        }
        if let Some(arr) = payload.get("candidateUsers").and_then(|x| x.as_array()) {
            for c in arr {
                if let Some(id) = c.as_str().and_then(|s| s.parse::<i64>().ok()) {
                    recipients.push(id);
                }
            }
        }
        recipients.sort_unstable();
        recipients.dedup();
        recipients.truncate(50);
        let title = format!("有一笔{}待您审批", pk_label(pk));
        let content = biz.map(|b| format!("业务单号：{b}"));
        for uid in recipients {
            if Some(uid) == applicant {
                continue; // 跳过申请人自审（candidate.user(applicantId) 类配置）
            }
            let dedup = format!("task:{task_id}:{uid}");
            let r = sqlx::query(&format!(
                "{ii} sys_notification (user_id, type, title, content, link, is_read, dedup_key)
                 VALUES (?, 'flow', ?, ?, '/flow/todo', 0, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(uid)
            .bind(&title)
            .bind(content.as_deref())
            .bind(&dedup)
            .execute(&mut **tx)
            .await?;
            if r.rows_affected() > 0 {
                notified.push(uid);
            }
        }
        return Ok(notified);
    }
    // 节点办结抄送(方案A)：flow.task.completed 携带该节点 oa:cc 解析出的被抄送人列表，
    // 逐条写 flow_cc（去重沿用 spec#1 写法）。与 flow.approved 业务回写互斥（不同 routing_key）。
    if routing_key == "flow.task.completed" {
        let inst_id = payload
            .get("instanceId")
            .or_else(|| payload.get("processInstanceId"))
            .and_then(|x| x.as_str());
        let cc_ids: Vec<i64> = payload
            .get("cc")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_i64()).collect())
            .unwrap_or_default();
        if let Some(iid) = inst_id {
            if !cc_ids.is_empty() {
                let pk = payload.get("processKey").and_then(|x| x.as_str());
                // title：processName 优先，回退 processKey
                let title = payload
                    .get("processName")
                    .and_then(|x| x.as_str())
                    .filter(|s| !s.is_empty())
                    .or(pk);
                // 操作人 id（字符串）→ i64，作 from_user_id
                let from_uid: Option<i64> = payload
                    .get("operatorId")
                    .or_else(|| payload.get("assignee"))
                    .and_then(|x| x.as_str())
                    .and_then(|s| s.parse::<i64>().ok());
                // 去重 + 限量 50，防资源放大
                let mut uniq: Vec<i64> = cc_ids;
                uniq.sort_unstable();
                uniq.dedup();
                uniq.truncate(50);
                for cc in uniq {
                    // 幂等：同 (instance_id, cc_user_id) 已存在则跳过，避免重复消费/多节点重复抄送
                    let exists: i64 = sqlx::query_scalar(
                        "SELECT EXISTS(SELECT 1 FROM flow_cc WHERE instance_id = ? AND cc_user_id = ?)",
                    )
                    .bind(iid)
                    .bind(cc)
                    .fetch_one(&mut **tx)
                    .await?;
                    if exists != 0 {
                        continue;
                    }
                    sqlx::query(
                        "INSERT INTO flow_cc(instance_id, process_key, title, cc_user_id, from_user_id)
                         VALUES (?, ?, ?, ?, ?)",
                    )
                    .bind(iid)
                    .bind(pk)
                    .bind(title)
                    .bind(cc)
                    .bind(from_uid)
                    .execute(&mut **tx)
                    .await?;
                    // 抄送也写一条站内信，让铃铛（查 sys_notification）即时亮起（item3 闭环）。
                    let cc_title = format!("{}抄送给您", title.unwrap_or("流程"));
                    let cc_dedup = format!("cc:{iid}:{cc}");
                    let r = sqlx::query(&format!(
                        "{ii} sys_notification (user_id, type, title, content, link, is_read, dedup_key)
                         VALUES (?, 'flow', ?, NULL, '/flow/cc', 0, ?)",
                        ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
                    ))
                    .bind(cc)
                    .bind(&cc_title)
                    .bind(&cc_dedup)
                    .execute(&mut **tx)
                    .await?;
                    if r.rows_affected() > 0 {
                        notified.push(cc);
                    }
                }
                tracing::info!(
                    instance = iid,
                    "[outbox-consumer] flow.task.completed → flow_cc"
                );
            }
        }
        return Ok(notified);
    }
    if routing_key != "flow.approved" {
        return Ok(notified);
    }
    let pk = match process_key {
        Some(s) => s,
        None => return Ok(notified),
    };
    let iid = match instance_id {
        Some(s) => s,
        None => return Ok(notified),
    };

    let vars = payload
        .get("vars")
        .cloned()
        .unwrap_or_else(|| Value::Object(Default::default()));
    let applicant_id = payload
        .get("applicantId")
        .and_then(|x| x.as_i64())
        .or_else(|| vars.get("applicantId").and_then(|x| x.as_i64()));
    let applicant_username = payload
        .get("applicantUsername")
        .and_then(|x| x.as_str())
        .map(String::from)
        .or_else(|| {
            vars.get("applicantUsername")
                .and_then(|x| x.as_str())
                .map(String::from)
        });
    let outcome = vars
        .get("lastOutcome")
        .and_then(|x| x.as_str())
        .unwrap_or("approve");

    match pk {
        "leave" => {
            let days = vars.get("days").and_then(|x| x.as_f64());
            let reason = vars
                .get("reason")
                .and_then(|x| x.as_str())
                .map(String::from);
            sqlx::query(
                &format!("{ii} biz_leave_record
                    (instance_id, business_key, applicant_id, applicant_username, days, reason, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?)", ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO)
            )
            .bind(iid).bind(business_key).bind(applicant_id).bind(applicant_username)
            .bind(days).bind(reason).bind(outcome)
            .execute(&mut **tx).await?;
            tracing::info!(instance = iid, "[outbox-consumer] leave → biz_leave_record");
        }
        "expense" => {
            let amount = vars.get("amount").and_then(|x| x.as_f64());
            let category = vars
                .get("category")
                .and_then(|x| x.as_str())
                .map(String::from);
            let title = vars.get("title").and_then(|x| x.as_str()).map(String::from);
            sqlx::query(
                &format!("{ii} biz_expense_record
                    (instance_id, business_key, applicant_id, applicant_username, amount, category, title, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)", ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO)
            )
            .bind(iid).bind(business_key).bind(applicant_id).bind(applicant_username)
            .bind(amount).bind(category).bind(title).bind(outcome)
            .execute(&mut **tx).await?;
            tracing::info!(
                instance = iid,
                "[outbox-consumer] expense → biz_expense_record"
            );
        }
        "overtime" => {
            let hours = vars.get("hours").and_then(|x| x.as_f64());
            let reason = vars
                .get("reason")
                .and_then(|x| x.as_str())
                .map(String::from);
            let ot_date = vars
                .get("otDate")
                .and_then(|x| x.as_str())
                .map(String::from)
                .or_else(|| vars.get("date").and_then(|x| x.as_str()).map(String::from));
            sqlx::query(
                &format!("{ii} biz_overtime_record
                    (instance_id, business_key, applicant_id, applicant_username, hours, reason, ot_date, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)", ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO)
            )
            .bind(iid).bind(business_key).bind(applicant_id).bind(applicant_username)
            .bind(hours).bind(reason).bind(ot_date).bind(outcome)
            .execute(&mut **tx).await?;
            tracing::info!(
                instance = iid,
                "[outbox-consumer] overtime → biz_overtime_record"
            );
        }
        _ => {
            // 其余 8 条 Top-10 流程：双写 —— 各自 typed 专用表 + 仍写 generic 兜底。
            // 双写保证现有 /biz/records、MyRecords 页与 smoke supply-apply→generic 断言不被破坏，
            // 同时让每条流程拥有 typed 业务记录（供报表 / 未来业务模块查询）。
            write_specialized(
                tx,
                pk,
                iid,
                business_key,
                applicant_id,
                applicant_username.as_deref(),
                outcome,
                &vars,
            )
            .await?;
            write_generic(
                tx,
                pk,
                iid,
                business_key,
                applicant_id,
                applicant_username.as_deref(),
                outcome,
                &vars,
            )
            .await?;
        }
    }

    // 审批完成 → 给申请人发一条真实站内通知（同事务，与业务回写原子提交，保证不丢）。
    // 让通知中心是「活」的：每次审批都会在申请人铃铛里出现新消息。
    if let Some(uid) = applicant_id {
        let verb = if outcome == "approve" {
            "通过"
        } else {
            "驳回"
        };
        let title = format!("您的{}申请已{}", pk_label(pk), verb);
        let content = business_key.map(|b| format!("业务单号：{b}"));
        let dedup = format!("approved:{iid}:{uid}");
        let r = sqlx::query(&format!(
            "{ii} sys_notification (user_id, type, title, content, link, is_read, dedup_key)
             VALUES (?, 'flow', ?, ?, '/flow/my-records', 0, ?)",
            ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
        ))
        .bind(uid)
        .bind(&title)
        .bind(content.as_deref())
        .bind(&dedup)
        .execute(&mut **tx)
        .await?;
        if r.rows_affected() > 0 {
            notified.push(uid);
        }
    }
    Ok(notified)
}

/// process_key → 中文流程名（用于通知标题）。未知 key 回退为「事项」。
fn pk_label(pk: &str) -> &'static str {
    match pk {
        "leave" => "请假",
        "expense" => "报销",
        "overtime" => "加班",
        "business-trip" => "出差",
        "seal-apply" => "用章",
        "vehicle-apply" => "用车",
        "entry" => "入职",
        "resignation" => "离职",
        "contract-approve" => "合同",
        "outgoing-doc" => "发文",
        "supply-apply" => "用品申请",
        _ => "事项",
    }
}

/// 通用归档（兜底，所有非 leave/expense/overtime 流程都写一份，保证向后兼容）。
#[allow(clippy::too_many_arguments)]
async fn write_generic<'e>(
    tx: &mut oa_infra::DbTx<'e>,
    pk: &str,
    iid: &str,
    business_key: Option<&str>,
    applicant_id: Option<i64>,
    applicant_username: Option<&str>,
    outcome: &str,
    vars: &Value,
) -> sqlx::Result<()> {
    let payload_str = serde_json::to_string(vars).unwrap_or_else(|_| "{}".into());
    sqlx::query(
        &format!("{ii} biz_generic_record
            (instance_id, process_key, business_key, applicant_id, applicant_username, outcome, payload)
         VALUES (?, ?, ?, ?, ?, ?, ?)", ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO),
    )
    .bind(iid)
    .bind(pk)
    .bind(business_key)
    .bind(applicant_id)
    .bind(applicant_username)
    .bind(outcome)
    .bind(&payload_str)
    .execute(&mut **tx)
    .await?;
    tracing::info!(
        instance = iid,
        process = pk,
        "[outbox-consumer] {pk} → biz_generic_record"
    );
    Ok(())
}

/// 按 process_key 写各自 typed 专用业务表（覆盖剩余 8 条 Top-10 流程）。
/// 字段从 flow.approved 的 vars 中提取，键名与 flow_form_schema seed 对齐。
#[allow(clippy::too_many_arguments)]
async fn write_specialized<'e>(
    tx: &mut oa_infra::DbTx<'e>,
    pk: &str,
    iid: &str,
    business_key: Option<&str>,
    applicant_id: Option<i64>,
    applicant_username: Option<&str>,
    outcome: &str,
    vars: &Value,
) -> sqlx::Result<()> {
    let s = |k: &str| vars.get(k).and_then(|x| x.as_str()).map(String::from);
    let f = |k: &str| vars.get(k).and_then(|x| x.as_f64());
    let i = |k: &str| vars.get(k).and_then(|x| x.as_i64());
    let bf = |k: &str| {
        vars.get(k)
            .and_then(|x| x.as_bool())
            .map(|v| if v { 1_i64 } else { 0_i64 })
    };
    match pk {
        "business-trip" => {
            sqlx::query(&format!(
                "{ii} biz_trip_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     destination, start_date, end_date, abroad, reason, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("destination"))
            .bind(s("startDate"))
            .bind(s("endDate"))
            .bind(bf("abroad"))
            .bind(s("reason"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        "seal-apply" => {
            sqlx::query(&format!(
                "{ii} biz_seal_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     seal_type, file_name, copies, reason, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("sealType"))
            .bind(s("fileName"))
            .bind(i("copies"))
            .bind(s("reason"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        "vehicle-apply" => {
            sqlx::query(&format!(
                "{ii} biz_vehicle_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     use_date, destination, passengers, reason, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("useDate"))
            .bind(s("destination"))
            .bind(i("passengers"))
            .bind(s("reason"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        "entry" => {
            sqlx::query(&format!(
                "{ii} biz_entry_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     candidate_name, dept, position, entry_date, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("candidateName"))
            .bind(s("dept"))
            .bind(s("position"))
            .bind(s("entryDate"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        "resignation" => {
            sqlx::query(&format!(
                "{ii} biz_resignation_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     last_date, reason, handover, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("lastDate"))
            .bind(s("reason"))
            .bind(s("handover"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        "contract-approve" => {
            sqlx::query(&format!(
                "{ii} biz_contract_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     contract_name, party, amount, start_date, end_date, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("contractName"))
            .bind(s("party"))
            .bind(f("amount"))
            .bind(s("startDate"))
            .bind(s("endDate"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        "outgoing-doc" => {
            sqlx::query(&format!(
                "{ii} biz_outdoc_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     title, doc_type, content, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("title"))
            .bind(s("docType"))
            .bind(s("content"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
            // 打通公文台账（高级流程节点）：若由台账「提交审批」发起(带 docId),
            // 审批结果回写 doc_outgoing —— 通过→已签发(issued)、驳回→退回草稿(draft)。
            if let Some(doc_id) = i("docId") {
                if outcome == "approve" {
                    sqlx::query(&format!(
                        "UPDATE doc_outgoing SET status = 'issued', issued_date = {today}
                         WHERE id = ? AND deleted_at IS NULL",
                        today = oa_infra::dialect::TODAY
                    ))
                    .bind(doc_id)
                    .execute(&mut **tx)
                    .await?;
                } else {
                    sqlx::query(
                        "UPDATE doc_outgoing SET status = 'draft' WHERE id = ? AND deleted_at IS NULL",
                    )
                    .bind(doc_id)
                    .execute(&mut **tx)
                    .await?;
                }
            }
        }
        "supply-apply" => {
            sqlx::query(&format!(
                "{ii} biz_supply_record
                    (instance_id, business_key, applicant_id, applicant_username,
                     item_name, qty, reason, outcome)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                ii = oa_infra::dialect::INSERT_OR_IGNORE_INTO
            ))
            .bind(iid)
            .bind(business_key)
            .bind(applicant_id)
            .bind(applicant_username)
            .bind(s("itemName"))
            .bind(i("qty"))
            .bind(s("reason"))
            .bind(outcome)
            .execute(&mut **tx)
            .await?;
        }
        _ => {} // 未知流程不写专用表，仅由 write_generic 兜底
    }
    Ok(())
}
