//! Just enough VMT (KeyValues text) to read texture keys and flags.

mod edit;
mod pairs;
mod stack;
#[cfg(test)]
mod tests;
mod tokens;

pub use edit::set;
pub use pairs::Block;
pub use tokens::truthy;

/// The root-level `$basetexture` value, or for a patch material its
/// `include` target as `Err`. It ignores a patch's `insert` / `replace`
/// blocks: read a whole chain with `patch::get` for what the engine draws.
pub fn base_texture(text: &str) -> Option<Result<String, String>> {
    match value(text, "$basetexture") {
        Some(v) => Some(Ok(v)),
        None if is_patch(text) => value(text, "include").map(Err),
        None => None,
    }
}

/// The value of root-level `key` (case-insensitive).
pub fn value(text: &str, key: &str) -> Option<String> {
    value_in(text, key, Block::Root)
}

/// The value of `key` (case-insensitive) in `block`, as the engine sees
/// it on PC: a hardware block that applies (`">=dx90"`) overrides the
/// level it sits in, otherwise the first pair wins.
pub fn value_in(text: &str, key: &str, block: Block) -> Option<String> {
    pairs::pairs(text)
        .into_iter()
        .filter(|p| p.key.eq_ignore_ascii_case(key) && block.holds(p.at))
        .min_by_key(|p| !p.at.applies)
        .map(|p| p.value.to_owned())
}

/// Whether the material is a patch: only those `include` another.
pub fn is_patch(text: &str) -> bool {
    matches!(tokens::tokens(text).first(), Some(tokens::Tok::Word(w)) if w.eq_ignore_ascii_case("patch"))
}
