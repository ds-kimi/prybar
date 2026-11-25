//! Patch materials: a VMT that `include`s another and adds or replaces
//! keys.

use super::vmt::{self, Block};
use super::{normalize, Sources};

/// Patch chains deeper than this are cut, as the engine cuts them.
const MAX_DEPTH: usize = 10;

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

/// Why a patch chain stopped before a real material.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Broken {
    /// The included VMT is in no root (its path is the last include).
    Missing(String),
    /// A cycle, a chain too deep, or a read error.
    Other(String),
}

/// The patch chain from the material to the one it ends on (the last
/// text, read whole), and why the chain broke, if it did.
pub fn chain(text: String, sources: &Sources) -> (Vec<String>, Option<String>) {
    let (texts, _, broken) = chain_with_paths(text, sources);
    let why = broken.map(|b| match b {
        Broken::Missing(w) | Broken::Other(w) => w,
    });
    (texts, why)
}

/// `chain` plus the `materials/...vmt` path of every included material
/// (one fewer than the texts: the first is the material itself).
pub fn chain_with_paths(
    text: String,
    sources: &Sources,
) -> (Vec<String>, Vec<String>, Option<Broken>) {
    let mut chain = vec![text];
    let mut seen: Vec<String> = Vec::new();
    while let Some(path) = chain.last().and_then(|t| include(t)) {
        if seen.contains(&path) || chain.len() > MAX_DEPTH {
            let why = format!("chain is cyclic or deeper than {MAX_DEPTH} includes at {path}");
            return (chain, seen, Some(Broken::Other(why)));
        }
        seen.push(path.clone());
        let broken = match sources.read(&path) {
            Ok(Some(f)) => {
                chain.push(String::from_utf8_lossy(&f.bytes).into_owned());
                continue;
            }
            Ok(None) => Broken::Missing(format!("{path} not found")),
            Err(e) => Broken::Other(format!("{path}: {e}")),
        };
        return (chain, seen, Some(broken));
    }
    (chain, seen, None)
}

/// The `materials/...vmt` a patch material includes.
fn include(text: &str) -> Option<String> {
    let inc = vmt::is_patch(text)
        .then(|| vmt::value_in(text, "include", Block::Root))
        .flatten()?;
    let n = normalize(&inc);
    Some(format!(
        "materials/{}.vmt",
        n.strip_prefix("materials/").unwrap_or(&n)
    ))
}
