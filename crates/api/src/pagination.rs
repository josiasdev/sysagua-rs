use serde::Deserialize;

#[derive(Debug, Deserialize, Default)]
pub struct Pagination {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
    pub q: Option<String>,
}

impl Pagination {
    pub fn limit_offset(&self) -> (i64, i64) {
        let per_page = self.per_page.unwrap_or(50).clamp(1, 100);
        let page = self.page.unwrap_or(1).max(1);
        (per_page, (page - 1) * per_page)
    }

    pub fn search(&self) -> Option<String> {
        let term = self.q.as_deref().map(str::trim).filter(|s| !s.is_empty())?;
        Some(format!("%{term}%"))
    }
}
