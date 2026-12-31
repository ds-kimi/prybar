use super::search::{Found, Part};
use super::{skip, Query, LINK};
use std::path::Path;
use walkdir::{DirEntry, WalkDir};

/// The matches under `tree`, with paths relative to `base`. Links are not
/// followed: they can loop, or lead out of the game.
pub fn walk(tree: &Path, base: &Path, query: &Query) -> Part {
    let mut part = Part::default();
    // `.git` and the like: never game content, and thousands of files.
    let hidden = |e: &DirEntry| e.depth() > 0 && e.file_name().to_string_lossy().starts_with('.');
    let entries = WalkDir::new(tree).into_iter();
    for entry in entries.filter_entry(|e| !hidden(e)) {
        match entry {
            Ok(e) => visit(&e, base, query, &mut part),
            Err(e) => {
                let at = e.path().unwrap_or(tree).to_path_buf();
                part.skipped.push(skip(&at, e));
            }
        }
    }
    part
}

fn visit(entry: &DirEntry, base: &Path, query: &Query, part: &mut Part) {
    let (at, kind) = (entry.path(), entry.file_type());
    if kind.is_dir() || entry.depth() == 0 {
        return;
    }
    let inner = at.strip_prefix(base).unwrap_or(at).to_string_lossy();
    let path = match std::path::MAIN_SEPARATOR {
        '\\' => inner.replace('\\', "/"),
        _ => inner.into_owned(),
    };
    let matched = query.matches(&path);
    // A linked folder may hide matches whatever its own name is.
    if kind.is_symlink() && (matched || at.is_dir()) {
        part.skipped.push(skip(at, LINK));
    } else if matched && kind.is_file() {
        match (entry.metadata(), at.to_str()) {
            (Ok(m), Some(_)) => part.found.push(Found {
                path,
                size: m.len(),
            }),
            (Err(e), _) => part.skipped.push(skip(at, e)),
            (_, None) => part.skipped.push(skip(at, "name is not valid Unicode")),
        }
    }
}
