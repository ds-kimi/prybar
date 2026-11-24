//! KeyValues pairs with the block they sit in.

use super::tokens::{on_pc, tokens, Tok};

/// Which pairs a lookup reads, by the block right under the root (the
/// shader name or `patch`): a patch's `insert` and `replace` blocks
/// (applied as in `patch::get`), only root-level pairs, or all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Any,
    Root,
    Named(&'static str),
}

impl Block {
    pub fn holds(self, block: Option<&str>) -> bool {
        match self {
            Block::Any => true,
            Block::Root => block.is_none(),
            Block::Named(n) => block.is_some_and(|b| b.eq_ignore_ascii_case(n)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair<'a> {
    /// Name of the block under the root holding the pair, if any.
    pub block: Option<&'a str>,
    pub key: &'a str,
    pub value: &'a str,
}

/// Stands for a block whose platform condition is false: nothing under
/// it is read.
const SKIP: &str = "\u{1}";

/// Every pair in file order, skipping those whose condition is false on
/// PC. A word followed by `{` (or by a condition, then `{`) opens a
/// block; a stray brace or condition is skipped so one oddity does not
/// shift every later pair.
pub fn pairs(text: &str) -> Vec<Pair<'_>> {
    let toks = tokens(text);
    let (mut out, mut stack, mut i) = (Vec::new(), Vec::new(), 0);
    while let Some(&tok) = toks.get(i) {
        i += 1;
        let Tok::Word(key) = tok else {
            brace(&mut stack, tok);
            continue;
        };
        let head = condition(&toks, i);
        let at = i + usize::from(head.is_some());
        let tail = condition(&toks, at + 1);
        let live = !stack.contains(&SKIP);
        match toks.get(at) {
            Some(Tok::Open) => stack.push(if head.is_none_or(on_pc) { key } else { SKIP }),
            Some(&Tok::Word(value)) if live && tail.is_none_or(on_pc) => {
                let block = stack.get(1).copied();
                out.push(Pair { block, key, value });
            }
            Some(Tok::Word(_)) => {}
            _ => continue,
        }
        i = at + 1 + usize::from(tail.is_some() && toks.get(at) != Some(&Tok::Open));
    }
    out
}

/// A brace without a name still opens a level, so its close does not
/// pop the block around it.
fn brace<'a>(stack: &mut Vec<&'a str>, tok: Tok<'a>) {
    match tok {
        Tok::Open => stack.push(""),
        Tok::Close => _ = stack.pop(),
        _ => {}
    }
}

/// The condition at `i`: after a value it applies to the pair, after a
/// block name to the block.
fn condition<'a>(toks: &[Tok<'a>], i: usize) -> Option<&'a str> {
    match toks.get(i) {
        Some(&Tok::Cond(c)) => Some(c),
        _ => None,
    }
}
