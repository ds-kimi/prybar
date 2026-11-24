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
/// [`Block::Any`] a pair right under the root wins over one in a nested
/// block (DX-level and GPU fallbacks hold keys for old hardware).
pub fn value_in(text: &str, key: &str, block: Block) -> Option<String> {
    let pairs = pairs::pairs(text);
    let mut found = pairs
        .iter()
        .filter(|p| p.key.eq_ignore_ascii_case(key) && block.holds(p.block));
    let first = found.clone().next();
    let root = found.find(|p| block == Block::Any && p.block.is_none());
    root.or(first).map(|p| p.value.to_owned())
}
