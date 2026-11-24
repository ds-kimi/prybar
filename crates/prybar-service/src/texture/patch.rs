//! Patch materials: a VMT that `include`s another and adds or replaces
//! keys.

use super::vmt::{self, Block};
use super::{normalize, Sources};

/// Patch chains deeper than this are cut: real ones have one level, and
/// a cycle (a patch including itself) must end.
const MAX_DEPTH: usize = 4;

/// The value of `key` once every patch of `chain` is applied, innermost
/// first, as the engine does: `insert` sets the key, `replace` only overwrites a
/// key the material below (or the patch's own `insert`) already has.
pub fn get(chain: &[String], key: &str) -> Option<String> {
    let [patch, below @ ..] = chain else {
        return None;
    };
    if below.is_empty() && vmt::is_patch(patch) {
        // The chain broke before a real material: its own blocks are all
        // there is, so both set keys.
        let block = |b| vmt::value_in(patch, key, Block::Named(b));
        return block("replace").or_else(|| block("insert"));
    }
    if below.is_empty() {
        return vmt::value(patch, key);
    }
    let under = vmt::value_in(patch, key, Block::Named("insert")).or_else(|| get(below, key));
    match vmt::value_in(patch, key, Block::Named("replace")) {
        Some(new) if has(patch, below, key) => Some(new),
        _ => under,
    }
}

/// Whether `key` exists where the engine looks before a `replace`: the
/// patch's own `insert`, or the root level of the material below.
fn has(patch: &str, below: &[String], key: &str) -> bool {
    if vmt::value_in(patch, key, Block::Named("insert")).is_some() {
        return true;
    }
    match below {
        [only] => vmt::value_in(only, key, Block::Root).is_some(),
        [next, rest @ ..] => has(next, rest, key),
        [] => false,
    }
}

/// The patch chain from the material to the one it ends on (the last
/// text, read whole), and why the chain broke, if it did.
pub fn chain(text: String, sources: &Sources) -> (Vec<String>, Option<String>) {
    let mut chain = vec![text];
    let include = |t: &String| {
        vmt::is_patch(t)
            .then(|| vmt::value_in(t, "include", Block::Root))
            .flatten()
    };
    while let Some(inc) = chain.last().and_then(include) {
        if chain.len() > MAX_DEPTH {
            let why = format!("chain is cyclic or deeper than {MAX_DEPTH} includes");
            return (chain, Some(why));
        }
        let path = format!("materials/{}.vmt", {
            let n = normalize(&inc);
            n.strip_prefix("materials/").unwrap_or(&n).to_owned()
        });
        match sources.read(&path) {
            Ok(Some(f)) => chain.push(String::from_utf8_lossy(&f.bytes).into_owned()),
            Ok(None) => return (chain, Some(format!("{path} not found"))),
            Err(e) => return (chain, Some(format!("{path}: {e}"))),
        }
    }
    (chain, None)
}
