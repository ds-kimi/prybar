//! Patch materials: a VMT that `include`s another and adds or replaces
//! keys.

use super::vmt::{self, Block};
use super::{normalize, Sources};

/// Patch chains deeper than this are cut: real ones have one level, and
/// a cycle (a patch including itself) must end.
const MAX_DEPTH: usize = 4;

/// The texts to read a key from, in priority order, each with the block
/// that counts: every patch's `replace`, then the material at the end of
/// the chain whole, then every patch's `insert`, innermost first. The
/// second value says why the chain broke, if it did.
pub fn layers(text: String, sources: &Sources) -> (Vec<(String, Block)>, Option<String>) {
    let mut chain = vec![text];
    let mut broken = None;
    while chain.len() <= MAX_DEPTH {
        let Some(inc) = chain.last().and_then(|t| vmt::value(t, "include")) else {
            break;
        };
        let path = format!(
            "materials/{}.vmt",
            normalize(&inc).trim_start_matches("materials/")
        );
        match sources.read(&path) {
            Ok(Some(f)) => chain.push(String::from_utf8_lossy(&f.bytes).into_owned()),
            Ok(None) => broken = Some(format!("{path} not found")),
            Err(e) => broken = Some(format!("{path}: {e}")),
        }
        if broken.is_some() {
            break;
        }
    }
    let last = chain.pop().unwrap_or_default();
    let mut out: Vec<_> = chain
        .iter()
        .map(|t| (t.clone(), Block::Named("replace")))
        .collect();
    out.push((last, Block::Any));
    out.extend(chain.into_iter().rev().map(|t| (t, Block::Named("insert"))));
    (out, broken)
}
