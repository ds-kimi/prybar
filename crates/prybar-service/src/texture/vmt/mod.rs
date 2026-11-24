//! Just enough VMT (KeyValues text) to read texture keys and flags.

mod pairs;
#[cfg(test)]
mod tests;
mod tokens;

pub use pairs::Block;
pub use tokens::truthy;

/// The `$basetexture` value, or the `include` target of a patch material
/// as `Err` so the caller can follow it once.
pub fn base_texture(text: &str) -> Option<Result<String, String>> {
    match value(text, "$basetexture") {
        Some(v) => Some(Ok(v)),
        None => value(text, "include").map(Err),
    }
}

/// The value of the first `key` (case-insensitive) anywhere in the file.
pub fn value(text: &str, key: &str) -> Option<String> {
    value_in(text, key, Block::Any)
}

/// The value of the first `key` (case-insensitive) in `block`. Pairs
/// whose platform condition does not hold on PC are skipped. With
/// [`Block::Any`] a root-level pair wins over one in a nested block, and
/// a nested block for old hardware (`"<dx90"`, `"GPU<2"`) comes last.
pub fn value_in(text: &str, key: &str, block: Block) -> Option<String> {
    let rank = |b: Option<&str>| match b {
        None => 0,
        Some(b) if b.contains('<') => 2,
        Some(_) => 1,
    };
    pairs::pairs(text)
        .into_iter()
        .filter(|p| p.key.eq_ignore_ascii_case(key) && block.holds(p.block))
        .min_by_key(|p| rank(p.block))
        .map(|p| p.value.to_owned())
}

/// Whether the material is a patch: only those `include` another.
pub fn is_patch(text: &str) -> bool {
    matches!(tokens::tokens(text).first(), Some(tokens::Tok::Word(w)) if w.eq_ignore_ascii_case("patch"))
}
