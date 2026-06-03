//! 启动 seed：库为空时写入 admin + 5 个 demo 用户
use oa_auth::password;
use oa_common::AppResult;
use oa_infra::DbPool;

use crate::repo;

pub async fn seed_if_empty(pool: &DbPool) -> AppResult<()> {
    let total = repo::count_total(pool).await?;
    if total > 0 {
        tracing::info!(total, "sys_user 已有数据，跳过 seed");
        return Ok(());
    }

    tracing::info!("sys_user 为空，开始 seed 初始数据...");

    let admin_pwd =
        std::env::var("OA_INIT_ADMIN_PASSWORD").unwrap_or_else(|_| "Admin@123456".into());
    let admin_hash = password::hash(&admin_pwd)
        .map_err(|e| oa_common::AppError::Internal(format!("hash admin: {e}")))?;
    let demo_hash = password::hash("Demo@123456")
        .map_err(|e| oa_common::AppError::Internal(format!("hash demo: {e}")))?;

    // admin
    let admin_id = oa_infra::insert_returning_id!(
        pool,
        "INSERT INTO sys_user
            (username, password_hash, nickname, real_name, dept_name, position_name,
             status, is_admin)
         VALUES ('admin', ?, '超级管理员', '系统管理员', '总裁办', 'CEO',
                 1, 1)",
        &admin_hash,
    )?;
    sqlx::query("INSERT INTO sys_user_role(user_id, role_code) VALUES (?, 'super_admin')")
        .bind(admin_id)
        .execute(pool)
        .await?;

    // 5 个 demo
    type DemoSeed = (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static [&'static str],
    );
    let demos: &[DemoSeed] = &[
        (
            "zhangsan",
            "张三",
            "13911112222",
            "研发-后端",
            "高级工程师",
            &["employee"],
        ),
        (
            "lisi",
            "李四",
            "13922223333",
            "销售-华南区",
            "区域经理",
            &["manager", "employee"],
        ),
        (
            "wangwu",
            "王五",
            "13933334444",
            "法务部",
            "法务总监",
            &["manager", "legal"],
        ),
        (
            "zhaoliu",
            "赵六",
            "13944445555",
            "行政部",
            "行政经理",
            &["admin_clerk"],
        ),
        (
            "qianqi",
            "钱七",
            "13955556666",
            "人力资源部",
            "HR 经理",
            &["hr", "manager"],
        ),
    ];

    for (username, nickname, mobile, dept, pos, roles) in demos {
        let uid: i64 = oa_infra::insert_returning_id!(
            pool,
            "INSERT INTO sys_user
                (username, password_hash, nickname, real_name, mobile, dept_name,
                 position_name, status, is_admin, created_by, updated_by)
             VALUES (?, ?, ?, ?, ?, ?, ?, 1, 0, ?, ?)",
            username,
            &demo_hash,
            nickname,
            nickname,
            mobile,
            dept,
            pos,
            admin_id,
            admin_id,
        )?;

        for r in *roles {
            sqlx::query("INSERT INTO sys_user_role(user_id, role_code) VALUES (?, ?)")
                .bind(uid)
                .bind(*r)
                .execute(pool)
                .await?;
        }
    }

    tracing::info!(
        admin_password = %admin_pwd,
        demo_password = "Demo@123456",
        "✅ 初始账号已建立：admin / {} 个 demo 用户",
        demos.len()
    );

    Ok(())
}
