//! In-place VMT edits: one key set, added or removed, every other byte
//! (comments, case, quoting, line endings) left as it was. Reads pairs
//! with the same parser as every lookup, so an edit lands on the value
//! a lookup reads.

mod check;
mod quotes;
mod span;
#[cfg(test)]
mod tests;

use super::pairs::{pairs, Block, Pair};
use super::{is_patch, value_in};

/// `text` with `key` set to `value`, or removed when `value` is `None`.
/// A patch material is edited in its `replace` block when the key is
/// there, else in `insert` (created when missing): that is where the
/// engine reads it. Removing from a patch drops the key from both.
/// A key or value the format cannot hold (quotes, line breaks) and a
/// text with no material block are errors.
pub fn set(text: &str, key: &str, value: Option<&str>) -> Result<String, String> {
    check::check(key, value)?;
    let patch = is_patch(text);
    let Some(value) = value else {
        let blocks: &[Block] = match patch {
            true => &[Block::Named("insert"), Block::Named("replace")],
            false => &[Block::Root],
        };
        return Ok(remove(text, key, blocks));
    };
    let block = match patch {
        true if value_in(text, key, Block::Named("replace")).is_some() => Block::Named("replace"),
        true => Block::Named("insert"),
        false => Block::Root,
    };
    let found = pairs(text)
        .into_iter()
        .filter(|p| p.key.eq_ignore_ascii_case(key) && block.holds(p.at))
        .min_by_key(|p| !p.at.applies);
    match found {
        Some(p) => Ok(replace(text, &p, value)),
        None => add(text, key, value, block),
    }
}

/// Every pair of `key` in `blocks` cut out, last first so earlier
/// offsets stay valid.
fn remove(text: &str, key: &str, blocks: &[Block]) -> String {
    let mut out = text.to_owned();
    let cuts: Vec<_> = pairs(text)
        .into_iter()
        .filter(|p| p.key.eq_ignore_ascii_case(key) && blocks.iter().any(|b| b.holds(p.at)))
        .map(|p| span::pair(text, &p))
        .collect();
    for cut in cuts.into_iter().rev() {
        out.replace_range(cut, "");
    }
    out
}

/// The value of `p` swapped for `value`, quoted as it was; a bare value
/// gains quotes only when the new one needs them.
fn replace(text: &str, p: &Pair<'_>, value: &str) -> String {
    let start = span::offset(text, p.value);
    let end = start + p.value.len();
    let quoted = quotes::quoted(text, start);
    let bare_ok = !value.is_empty()
        && !value.contains(|c: char| c.is_whitespace() || matches!(c, '{' | '}' | '[' | ']'))
        && !value.contains("//");
    let new = match quoted || bare_ok {
        true => value.to_owned(),
        false => format!("\"{value}\""),
    };
    let mut out = text.to_owned();
    out.replace_range(start..end, &new);
    out
}

/// A new `"key" "value"` line at the end of `block`; for a patch with no
/// such block, the block itself at the end of the material.
fn add(text: &str, key: &str, value: &str, block: Block) -> Result<String, String> {
    let line = format!("\"{key}\" \"{value}\"");
    if let Some(close) = span::block_close(text, block) {
        return Ok(span::insert(text, close, &[line], block));
    }
    let Block::Named(name) = block else {
        return Err("no material block ({ ... }) to add the key to".into());
    };
    let root = span::block_close(text, Block::Root).ok_or("patch has no block")?;
    let lines = [name.to_owned(), "{".into(), format!("\t{line}"), "}".into()];
    Ok(span::insert(text, root, &lines, Block::Root))
}
