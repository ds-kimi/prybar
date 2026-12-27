//! The package search: run on every redraw, so a big package must not
//! cost an allocation per file.

use prybar_service::ops::ListReport;

/// The first `max` files whose path has `query` (lower case) in it, and
/// how many there are in all.
pub fn hits<'a>(r: &'a ListReport, query: &str, max: usize) -> (Vec<(&'a str, u64)>, usize) {
    let (mut shown, mut all) = (Vec::new(), 0);
    for e in r.entries.iter().filter(|e| contains(&e.path, query)) {
        all += 1;
        if shown.len() < max {
            shown.push((e.path.as_str(), e.size));
        }
    }
    (shown, all)
}

/// `path` has `query` in it, whatever the case of its ASCII letters.
fn contains(path: &str, query: &str) -> bool {
    let (path, query) = (path.as_bytes(), query.as_bytes());
    let Some(first) = query.first() else {
        return true;
    };
    let mut at = path.windows(query.len());
    at.any(|w| w[0].to_ascii_lowercase() == *first && w.eq_ignore_ascii_case(query))
}

#[cfg(test)]
#[test]
fn case_does_not_matter() {
    assert!(contains("Models/Crate.MDL", "crate.mdl"));
    assert!(contains("a", "") && contains("", ""));
    assert!(contains("materials/é.vmt", "é"));
    assert!(!contains("mdl", "mdlx") && !contains("models", "mdl"));
}
