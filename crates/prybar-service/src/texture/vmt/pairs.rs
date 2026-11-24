//! KeyValues pairs with the block they sit in.

use super::tokens::{tokens, Tok};

/// Which pairs a lookup reads, by the block right under the root (the
/// shader name or `patch`). Patches `replace` keys of the material they
/// include, but `insert` only adds keys it lacks, so a reader takes
/// `replace`, then the included material, then `insert`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    Any,
    Named(&'static str),
}

impl Block {
    pub fn holds(self, block: Option<&str>) -> bool {
        match self {
            Block::Any => true,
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

/// Every pair in file order, skipping those whose condition is false on
/// PC. A word followed by `{` opens a block; a stray brace or condition
/// is skipped so one oddity does not shift every later pair.
pub fn pairs(text: &str) -> Vec<Pair<'_>> {
    let toks = tokens(text);
    let (mut out, mut stack, mut i) = (Vec::new(), Vec::new(), 0);
    while let Some(&tok) = toks.get(i) {
        i += 1;
        let Tok::Word(key) = tok else {
            if tok == Tok::Close {
                stack.pop();
            }
            continue;
        };
        match toks.get(i) {
            Some(Tok::Open) => stack.push(key),
            Some(&Tok::Word(value)) => {
                let cond = condition(&toks, i + 1);
                i += usize::from(cond.is_some());
                if cond.is_none_or(on_pc) {
                    out.push(Pair {
                        block: stack.get(1).copied(),
                        key,
                        value,
                    });
                }
            }
            _ => continue,
        }
        i += 1;
    }
    out
}

/// The condition at `i`, which applies to the pair just before it.
fn condition<'a>(toks: &[Tok<'a>], i: usize) -> Option<&'a str> {
    match toks.get(i) {
        Some(&Tok::Cond(c)) => Some(c),
        _ => None,
    }
}

/// Evaluates a condition for the PC build: `||` of `&&` of possibly
/// negated symbols, where only `$WIN32` / `$WINDOWS` hold.
fn on_pc(cond: &str) -> bool {
    cond.split("||").any(|all| {
        all.split("&&").all(|term| {
            let term = term.trim();
            let (neg, sym) = match term.strip_prefix('!') {
                Some(s) => (true, s.trim()),
                None => (false, term),
            };
            let set = ["$WIN32", "$WINDOWS"]
                .iter()
                .any(|s| sym.eq_ignore_ascii_case(s));
            set != neg
        })
    })
}
