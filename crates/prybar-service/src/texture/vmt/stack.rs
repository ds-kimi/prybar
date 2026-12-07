//! The open blocks while walking a VMT.

use super::tokens::Tok;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// A named block: `patch`, `insert`, `Proxies`, ...
    Named,
    /// A hardware block that holds on a modern PC (`">=dx90"`): its keys
    /// count as its parent's and override them.
    Applies,
    /// A block that does not apply on PC: nothing under it is read.
    Skip,
}

/// Where a pair sits, ignoring the hardware blocks that apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place<'a> {
    /// The block right under the root (`insert`, `replace`), if any.
    pub block: Option<&'a str>,
    /// Named blocks around the pair: 1 for a root-level key.
    pub depth: usize,
    /// Inside a hardware block that applies, so it overrides the parent.
    pub applies: bool,
}

#[derive(Debug, Default)]
pub struct Stack<'a> {
    open: Vec<(&'a str, Kind)>,
}

impl<'a> Stack<'a> {
    /// Opens block `name`; `on` is whether it applies on PC when it is a
    /// hardware condition (`None` for a plain name). A block under a
    /// skipped one is skipped too.
    pub fn open(&mut self, name: &'a str, on: Option<bool>) {
        let kind = match on {
            _ if !self.live() => Kind::Skip,
            None => Kind::Named,
            Some(true) => Kind::Applies,
            Some(false) => Kind::Skip,
        };
        self.open.push((name, kind));
    }

    /// A brace without a name still opens a level, so its close does not
    /// close the block around it.
    pub fn brace(&mut self, tok: Tok<'a>) {
        match tok {
            Tok::Open(_) => self.open("", None),
            Tok::Close(_) => _ = self.open.pop(),
            _ => {}
        }
    }

    pub fn live(&self) -> bool {
        self.open.iter().all(|&(_, k)| k != Kind::Skip)
    }

    pub fn place(&self) -> Place<'a> {
        let named: Vec<&str> = self
            .open
            .iter()
            .filter(|&&(_, k)| k == Kind::Named)
            .map(|&(n, _)| n)
            .collect();
        Place {
            block: named.get(1).copied(),
            depth: named.len(),
            applies: self.open.iter().any(|&(_, k)| k == Kind::Applies),
        }
    }
}
