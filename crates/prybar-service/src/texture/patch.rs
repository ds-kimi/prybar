//! Patch materials: a VMT that `include`s another and adds or replaces
//! keys.

use super::vmt::{self, Block};
use super::{normalize, Sources};

/// Patch chains deeper than this are cut: real ones have one level, and
/// a cycle (a patch including itself) must end.
const MAX_DEPTH: usize = 4;

/// Texts to read a key from, in priority order, each with the block that
/// counts. See [`layers`].
pub type Layers = Vec<(String, Block)>;

/// Every patch's `replace`, then the material at the end of the chain
/// whole, then every patch's `insert`, innermost first. The second value
/// says why the chain broke, if it did.
pub fn layers(text: String, sources: &Sources) -> (Layers, Option<String>) {
    let (mut chain, broken) = follow(text, sources);
    let last = chain.pop().unwrap_or_default();
    let mut out: Layers = chain
        .iter()
        .map(|t| (t.clone(), Block::Named("replace")))
        .collect();
    out.push((last, Block::Any));
    out.extend(chain.into_iter().rev().map(|t| (t, Block::Named("insert"))));
    (out, broken)
}

/// The value of `key` from the first layer holding it.
pub fn get(layers: &[(String, Block)], key: &str) -> Option<String> {
    layers.iter().find_map(|(t, b)| vmt::value_in(t, key, *b))
}

/// The patch chain from `text` to the material it ends on.
fn follow(text: String, sources: &Sources) -> (Vec<String>, Option<String>) {
    let mut chain = vec![text];
    while let Some(inc) = chain.last().and_then(|t| vmt::value(t, "include")) {
        if chain.len() > MAX_DEPTH {
            let why = format!("chain is cyclic or deeper than {MAX_DEPTH} includes");
            return (chain, Some(why));
        }
        let path = format!(
            "materials/{}.vmt",
            normalize(&inc).trim_start_matches("materials/")
        );
        match sources.read(&path) {
            Ok(Some(f)) => chain.push(String::from_utf8_lossy(&f.bytes).into_owned()),
            Ok(None) => return (chain, Some(format!("{path} not found"))),
            Err(e) => return (chain, Some(format!("{path}: {e}"))),
        }
    }
    (chain, None)
}
