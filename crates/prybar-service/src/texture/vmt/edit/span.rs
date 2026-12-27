//! Byte positions in a VMT: tokens are slices of the text, so their
//! offsets come from the pointers.

use super::super::pairs::{pairs, Block, Pair};
use super::super::tokens::{tokens, Tok};
use super::quotes::quoted;
use std::ops::Range;

/// Where `part` (a slice of `text`) starts in `text`.
pub fn offset(text: &str, part: &str) -> usize {
    (part.as_ptr() as usize).saturating_sub(text.as_ptr() as usize)
}

/// What a pair occupies: its quotes and a trailing `[$...]` condition
/// included, and the whole line when nothing else is on it, so removing
/// a key leaves no blank line.
pub fn pair(text: &str, p: &Pair<'_>) -> Range<usize> {
    let mut start = offset(text, p.key);
    start -= usize::from(quoted(text, start));
    let value = offset(text, p.value);
    let mut end = value + p.value.len();
    end += usize::from(quoted(text, value) && text[end..].starts_with('"'));
    let rest = &text[end..];
    let line_end = end + rest.find('\n').unwrap_or(rest.len());
    let tail = &text[end..line_end];
    if tail.trim_start().starts_with('[') {
        end = tail.find(']').map_or(line_end, |i| end + i + 1);
    }
    let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
    let alone = text[line_start..start].trim().is_empty()
        && text[end..line_end].trim().is_empty()
        && line_start > 0;
    match alone {
        true => line_start..(line_end + 1).min(text.len()),
        false => start..end,
    }
}

/// The offset of the brace closing `block`: the first top-level block
/// for `Root`, a block of that name right under it for `Named`.
pub fn block_close(text: &str, block: Block) -> Option<usize> {
    let toks = tokens(text);
    let mut open: Vec<&str> = Vec::new();
    for (i, tok) in toks.iter().enumerate() {
        match *tok {
            Tok::Open(_) => {
                let name = match i.checked_sub(1).and_then(|j| toks.get(j)) {
                    Some(Tok::Cond(_)) => i.checked_sub(2).and_then(|j| toks.get(j)),
                    t => t,
                };
                open.push(match name {
                    Some(Tok::Word(w)) => w,
                    _ => "",
                });
            }
            Tok::Close(brace) => {
                let hit = match block {
                    Block::Root => open.len() == 1,
                    Block::Named(n) => open.len() == 2 && open[1].eq_ignore_ascii_case(n),
                };
                if hit {
                    return Some(offset(text, brace));
                }
                open.pop();
            }
            _ => {}
        }
    }
    None
}

/// `lines` added before the brace at `close`, one per line with the
/// indent of the block's last pair (or the brace's plus a tab) and the
/// file's line ending; inline when the brace shares its line.
pub fn insert(text: &str, close: usize, lines: &[String], block: Block) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let line_start = text[..close].rfind('\n').map_or(0, |i| i + 1);
    let own_line = line_start > 0 && text[line_start..close].trim().is_empty();
    let mut out = text.to_owned();
    if !own_line {
        let pad = if text[..close].ends_with(char::is_whitespace) {
            ""
        } else {
            " "
        };
        let inline: Vec<&str> = lines.iter().map(|l| l.trim()).collect();
        out.insert_str(close, &format!("{pad}{} ", inline.join(" ")));
        return out;
    }
    let last = pairs(text).into_iter().rfind(|p| block.holds(p.at));
    let indent = match last {
        Some(p) => {
            let at = offset(text, p.key);
            let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
            let lead = &text[from..at];
            lead[..lead.len() - lead.trim_start().len()].to_owned()
        }
        None => format!("{}\t", &text[line_start..close]),
    };
    let body: String = lines.iter().map(|l| format!("{indent}{l}{nl}")).collect();
    out.insert_str(line_start, &body);
    out
}
