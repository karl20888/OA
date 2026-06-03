//! 数据范围（data_scope）过滤片段生成（item5）。
//!
//! 纯函数：只内联 i64（部门/用户 id），不接受任何用户输入字符串，无 SQL 注入风险。
//! 列名由调用方按各表以白名单常量传入（非请求参数）。dept_col/company_col 为 None 表示
//! 该表无对应列，相应 scope 回退为"本人"，避免 SQL 引用不存在的列而报错。

/// 目标表的范围相关列名。
pub struct ScopeCols<'a> {
    /// "本人"维度列（用户表=id；业务表=归属人列，如 user_id / applicant_id）
    pub id_col: &'a str,
    /// 部门列（None=无部门列）
    pub dept_col: Option<&'a str>,
    /// 公司列（None=无公司列）
    pub company_col: Option<&'a str>,
}

/// 生成数据范围附加 WHERE 片段（形如 " AND dept_id IN (1,2)"）。`None`=不限制（全部数据）。
///
/// scope：1 本人 / 2 本部门 / 3 含下级 / 4 本公司 / 5 全部 / 9 自定义。
/// `dept_descendants` 仅在 scope=3/9 时由调用方预先查好传入（自定义范围亦可传入指定部门集合）。
pub fn data_scope_where(
    scope: i64,
    is_admin: bool,
    me_id: i64,
    my_dept: Option<i64>,
    my_company: Option<i64>,
    dept_descendants: &[i64],
    cols: &ScopeCols,
) -> Option<String> {
    // 超管或"全部数据"：不加限制（9 自定义虽 >=5 但不属"全部"，落到下方分支）
    if is_admin || (scope >= 5 && scope != 9) {
        return None;
    }
    let by_me = || format!(" AND {} = {me_id}", cols.id_col);
    let frag = match scope {
        // 本公司
        4 => match (cols.company_col, my_company) {
            (Some(col), Some(c)) => format!(" AND {col} = {c}"),
            _ => by_me(),
        },
        // 含下级 / 自定义
        3 | 9 => match cols.dept_col {
            Some(col) => {
                if dept_descendants.is_empty() {
                    match my_dept {
                        Some(d) => format!(" AND {col} = {d}"),
                        None => by_me(),
                    }
                } else {
                    let ids = dept_descendants
                        .iter()
                        .map(|i| i.to_string())
                        .collect::<Vec<_>>()
                        .join(",");
                    format!(" AND {col} IN ({ids})")
                }
            }
            None => by_me(),
        },
        // 本部门
        2 => match (cols.dept_col, my_dept) {
            (Some(col), Some(d)) => format!(" AND {col} = {d}"),
            _ => by_me(),
        },
        // 本人（含 1 与一切兜底）
        _ => by_me(),
    };
    Some(frag)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYS_USER: ScopeCols = ScopeCols {
        id_col: "id",
        dept_col: Some("dept_id"),
        company_col: Some("company_id"),
    };

    #[test]
    fn admin_sees_all() {
        assert_eq!(
            data_scope_where(1, true, 9, Some(3), Some(1), &[], &SYS_USER),
            None
        );
    }

    #[test]
    fn scope_all_no_limit() {
        assert_eq!(
            data_scope_where(5, false, 9, Some(3), Some(1), &[], &SYS_USER),
            None
        );
    }

    #[test]
    fn scope_self() {
        assert_eq!(
            data_scope_where(1, false, 9, Some(3), Some(1), &[], &SYS_USER),
            Some(" AND id = 9".into())
        );
    }

    #[test]
    fn scope_dept() {
        assert_eq!(
            data_scope_where(2, false, 9, Some(3), Some(1), &[], &SYS_USER),
            Some(" AND dept_id = 3".into())
        );
    }

    #[test]
    fn scope_company() {
        assert_eq!(
            data_scope_where(4, false, 9, Some(3), Some(7), &[], &SYS_USER),
            Some(" AND company_id = 7".into())
        );
    }

    #[test]
    fn scope_with_descendants() {
        assert_eq!(
            data_scope_where(3, false, 9, Some(3), Some(1), &[3, 4, 5], &SYS_USER),
            Some(" AND dept_id IN (3,4,5)".into())
        );
    }

    #[test]
    fn no_dept_col_falls_back_to_self() {
        let cols = ScopeCols {
            id_col: "drafter_id",
            dept_col: None,
            company_col: None,
        };
        assert_eq!(
            data_scope_where(2, false, 9, Some(3), None, &[], &cols),
            Some(" AND drafter_id = 9".into())
        );
        // 公司维度也回退本人
        assert_eq!(
            data_scope_where(4, false, 9, Some(3), Some(1), &[], &cols),
            Some(" AND drafter_id = 9".into())
        );
    }

    #[test]
    fn custom_id_col() {
        let cols = ScopeCols {
            id_col: "user_id",
            dept_col: Some("dept_id"),
            company_col: Some("company_id"),
        };
        assert_eq!(
            data_scope_where(1, false, 42, Some(3), Some(1), &[], &cols),
            Some(" AND user_id = 42".into())
        );
    }
}
