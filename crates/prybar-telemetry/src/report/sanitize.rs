//! Strips everything that could name a person, a path or a file.

use super::{quotes::unquote, words::plain_words};
use crate::event::{MAX_FRAMES, MAX_MESSAGE};

/// Panic text with quoted spans, paths, file names and the user name
/// replaced by placeholders, cut to `MAX_MESSAGE`.
pub fn message(raw: &str, user: Option<&str>) -> String {
    let mut text = raw.to_string();
    if let Some(u) = user.filter(|u| u.len() >= 2) {
        text = text.replace(u, "<user>");
    }
    let mut out = plain_words(&unquote(&text));
    if out.len() > MAX_MESSAGE {
        let mut cut = MAX_MESSAGE;
        while !out.is_char_boundary(cut) {
            cut -= 1;
        }
        out.truncate(cut);
    }
    out
}

/// Symbol names of prybar's own frames from a `std::backtrace` dump,
/// without the hash suffix; std, GPUI and file locations are dropped.
pub fn frames(backtrace: &str) -> Vec<String> {
    backtrace
        .lines()
        .filter_map(|l| l.trim().split_once(": "))
        .filter(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
        .map(|(_, sym)| sym.trim())
        .filter(|sym| sym.starts_with("prybar"))
        .map(|sym| match sym.rsplit_once("::h") {
            Some((head, hash)) if hash.bytes().all(|b| b.is_ascii_hexdigit()) => head,
            _ => sym,
        })
        .filter(|sym| sym.len() <= 200)
        .take(MAX_FRAMES)
        .map(String::from)
        .collect()
}
