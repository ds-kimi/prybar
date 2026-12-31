use crate::source::{has_wildcard, matches};
use crate::{Result, ServiceError};

/// What to look for, checked once and applied to every path.
#[derive(Debug)]
pub struct Query {
    pattern: String,
    /// With its dot, lower case.
    ext: Option<String>,
}

impl Query {
    pub fn new(query: &str, ext: Option<&str>) -> Result<Self> {
        if query.trim().is_empty() {
            return Err(ServiceError::Usage(
                "query is empty: give part of a file name, or a wildcard".into(),
            ));
        }
        let query = query.replace('\\', "/");
        let ext = ext.map(|e| e.trim().trim_start_matches('.').to_lowercase());
        Ok(Self {
            pattern: match has_wildcard(&query) {
                true => query,
                false => format!("*{query}*"),
            },
            ext: ext.filter(|e| !e.is_empty()).map(|e| format!(".{e}")),
        })
    }

    /// `path` is the whole inner path, with `/`.
    pub fn matches(&self, path: &str) -> bool {
        let ext = self.ext.as_ref();
        ext.is_none_or(|e| path.to_lowercase().ends_with(e)) && matches(&self.pattern, path)
    }
}
