//! KeyValues pairs with the block they sit in.

use super::stack::{Place, Stack};
use super::tokens::{on_pc, tokens, Tok};

/// Which pairs a lookup reads: the material's root level, or one block
/// right under the root (a patch's `insert` or `replace`, applied as in
/// `patch::get`). Deeper blocks (Proxies, shader fallbacks) never hold
/// the material's own keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Root,
    Named(&'static str),
}

impl Block {
    pub fn holds(self, at: Place<'_>) -> bool {
        match self {
            Block::Root => at.depth == 1,
            Block::Named(n) => at.depth == 2 && at.block.is_some_and(|b| b.eq_ignore_ascii_case(n)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair<'a> {
    pub at: Place<'a>,
    pub key: &'a str,
    pub value: &'a str,
}

/// Every pair in file order that applies on PC. A word followed by `{`
/// (or by a condition, then `{`) opens a block; a `[$...]` condition
/// after a value gates the pair; a stray brace or condition is skipped
/// so one oddity does not shift every later pair.
pub fn pairs(text: &str) -> Vec<Pair<'_>> {
    let toks = tokens(text);
    let (mut out, mut stack, mut i) = (Vec::new(), Stack::default(), 0);
    while let Some(&tok) = toks.get(i) {
        i += 1;
        let Tok::Word(key) = tok else {
            stack.brace(tok);
            continue;
        };
        let head = condition(&toks, i);
        let at = i + usize::from(head.is_some());
        let tail = condition(&toks, at + 1);
        match toks.get(at) {
            Some(Tok::Open(_)) => stack.open(key, applies(key, head)),
            Some(&Tok::Word(value)) if stack.live() && tail.is_none_or(on_pc) => {
                out.push(Pair {
                    at: stack.place(),
                    key,
                    value,
                });
            }
            Some(Tok::Word(_)) => {}
            _ => continue,
        }
        i = at + 1 + usize::from(tail.is_some() && !matches!(toks.get(at), Some(Tok::Open(_))));
    }
    out
}

/// The condition at `i`: after a value it applies to the pair, after a
/// block name to the block.
fn condition<'a>(toks: &[Tok<'a>], i: usize) -> Option<&'a str> {
    match toks.get(i) {
        Some(&Tok::Cond(c)) => Some(c),
        _ => None,
    }
}

/// `Some(false)` for a block whose `[$...]` condition fails on PC, else
/// whether a hardware block (`"<dx90"`, `">=dx90"`, `"GPU>=1"`) applies
/// on a modern PC (DirectX level 95, GPU level 3); `None` for any other
/// block name.
fn applies(name: &str, head: Option<&str>) -> Option<bool> {
    if head.is_some_and(|c| !on_pc(c)) {
        return Some(false);
    }
    let n = name.trim().to_ascii_lowercase();
    let (have, expr) = match n.strip_prefix("gpu") {
        Some(e) => (3, e.to_owned()),
        None if n.contains("dx") => (95, n.replacen("dx", "", 1)),
        None => return None,
    };
    let expr = expr.trim();
    let op = ["<=", ">=", "==", "<", ">"]
        .into_iter()
        .find(|o| expr.starts_with(o))?;
    // `dx90_20b` (DX 9 with shader model 2.0b) sits between 90 and 95;
    // against a level-95 PC every comparison with 90 gives the same answer.
    let num = expr[op.len()..].trim();
    let digits = num.find(|c: char| !c.is_ascii_digit()).unwrap_or(num.len());
    let want: u32 = num[..digits].parse().ok()?;
    Some(match op {
        "<=" => have <= want,
        ">=" => have >= want,
        "<" => have < want,
        ">" => have > want,
        _ => have == want,
    })
}
