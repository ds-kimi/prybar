use std::collections::HashMap;
use std::path::{Path, PathBuf};

use prybar_gma::Entry;

/// `<base><ext>` under `out`, or `<base> (2)<ext>` and so on when taken.
pub fn unique(out: &Path, base: &str, ext: &str) -> PathBuf {
    let first = out.join(format!("{base}{ext}"));
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| out.join(format!("{base} ({n}){ext}")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

pub fn case_collisions(entries: &[Entry]) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    for e in entries {
        *seen.entry(e.path.to_lowercase()).or_default() += 1;
    }
    let mut dup: Vec<String> = seen
        .into_iter()
        .filter(|(_, n)| *n > 1)
        .map(|(p, _)| p)
        .collect();
    dup.sort();
    dup
}
