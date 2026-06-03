use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PageQuery {
    #[serde(default = "default_page_no")]
    pub page_no: u32,
    #[serde(default = "default_page_size")]
    pub page_size: u32,
    pub sort: Option<String>,
    pub keyword: Option<String>,
}

fn default_page_no() -> u32 {
    1
}
fn default_page_size() -> u32 {
    20
}

impl PageQuery {
    pub fn offset(&self) -> u32 {
        (self.page_no.saturating_sub(1)) * self.page_size
    }
    pub fn limit(&self) -> u32 {
        self.page_size.min(200)
    }
}

impl Default for PageQuery {
    fn default() -> Self {
        Self {
            page_no: 1,
            page_size: 20,
            sort: None,
            keyword: None,
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PageResult<T> {
    pub page_no: u32,
    pub page_size: u32,
    pub total: u64,
    pub records: Vec<T>,
}

impl<T> PageResult<T> {
    pub fn new(page_no: u32, page_size: u32, total: u64, records: Vec<T>) -> Self {
        Self {
            page_no,
            page_size,
            total,
            records,
        }
    }

    pub fn empty(page_no: u32, page_size: u32) -> Self {
        Self {
            page_no,
            page_size,
            total: 0,
            records: vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── offset() 计算 ────────────────────────────────────────────────
    #[test]
    fn offset_is_zero_for_first_page() {
        let q = PageQuery {
            page_no: 1,
            page_size: 20,
            ..Default::default()
        };
        assert_eq!(q.offset(), 0);
    }

    #[test]
    fn offset_calculation_for_various_pages() {
        let q = PageQuery {
            page_no: 2,
            page_size: 20,
            ..Default::default()
        };
        assert_eq!(q.offset(), 20);

        let q3 = PageQuery {
            page_no: 3,
            page_size: 15,
            ..Default::default()
        };
        assert_eq!(q3.offset(), 30);
    }

    #[test]
    fn offset_saturates_at_zero_for_page_no_zero() {
        // page_no=0 经 saturating_sub(1) 变 0，offset = 0 * page_size = 0
        let q = PageQuery {
            page_no: 0,
            page_size: 20,
            ..Default::default()
        };
        assert_eq!(q.offset(), 0);
    }

    // ── limit() 上限 200 ─────────────────────────────────────────────
    #[test]
    fn limit_is_capped_at_200() {
        let q = PageQuery {
            page_no: 1,
            page_size: 500,
            ..Default::default()
        };
        assert_eq!(q.limit(), 200);
    }

    #[test]
    fn limit_returns_page_size_when_under_200() {
        let q = PageQuery {
            page_no: 1,
            page_size: 50,
            ..Default::default()
        };
        assert_eq!(q.limit(), 50);
    }

    #[test]
    fn limit_exactly_200_is_allowed() {
        let q = PageQuery {
            page_no: 1,
            page_size: 200,
            ..Default::default()
        };
        assert_eq!(q.limit(), 200);
    }

    // ── Default 值 ───────────────────────────────────────────────────
    #[test]
    fn default_page_query_has_sensible_values() {
        let q = PageQuery::default();
        assert_eq!(q.page_no, 1);
        assert_eq!(q.page_size, 20);
        assert_eq!(q.offset(), 0);
        assert_eq!(q.limit(), 20);
        assert!(q.sort.is_none());
        assert!(q.keyword.is_none());
    }

    // ── PageResult::new 和 empty ─────────────────────────────────────
    #[test]
    fn page_result_new_stores_fields_correctly() {
        let r = PageResult::new(2u32, 10u32, 35u64, vec![1i32, 2, 3]);
        assert_eq!(r.page_no, 2);
        assert_eq!(r.page_size, 10);
        assert_eq!(r.total, 35);
        assert_eq!(r.records.len(), 3);
    }

    #[test]
    fn page_result_empty_has_zero_total_and_no_records() {
        let r: PageResult<i32> = PageResult::empty(1, 20);
        assert_eq!(r.total, 0);
        assert!(r.records.is_empty());
    }
}
