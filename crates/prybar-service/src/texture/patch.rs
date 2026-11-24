//! Patch materials: a VMT that `include`s another and adds or replaces
//! keys.

use super::vmt::{self, Block};
use super::{normalize, Sources};

/// Patch chains deeper than this are cut: real ones have one level, and
/// a cycle (a patch including itself) must end.
const MAX_DEPTH: usize = 4;

/// The value of `key` once the chain is applied as the engine does:
/// every patch's `insert` keys (the outermost patch winning) are set on
/// the material at the end, then every `replace` key overwrites a key
/// that is now there. A chain that broke before a real material keeps
/// its patches' keys as they are.
pub fn get(chain: &[String], key: &str) -> Option<String> {
    let (patches, base) = match chain.split_last() {
        Some((last, rest)) if !vmt::is_patch(last) => (rest, Some(last)),
        _ => (chain, None),
    };
    let first = |b| {
        patches
            .iter()
            .find_map(|p| vmt::value_in(p, key, Block::Named(b)))
    };
    let under = first("insert").or_else(|| base.and_then(|b| vmt::value(b, key)));
    if under.is_some() || base.is_none() {
        first("replace").or(under)
    } else {
        None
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
