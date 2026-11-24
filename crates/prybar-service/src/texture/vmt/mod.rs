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
/// whose platform condition does not hold on PC are skipped.
pub fn value_in(text: &str, key: &str, block: Block) -> Option<String> {
    pairs::pairs(text)
        .into_iter()
        .find(|p| p.key.eq_ignore_ascii_case(key) && block.holds(p.block))
        .map(|p| p.value.to_owned())
}
