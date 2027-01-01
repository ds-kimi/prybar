use super::tokens::{tokens, Tok};

/// The shader of the material, `patch` for one that `include`s another.
pub fn shader(text: &str) -> Option<&str> {
    match tokens(text).first() {
        Some(Tok::Word(w)) => Some(w),
        _ => None,
    }
}

/// Whether the material is a patch: only those `include` another.
pub fn is_patch(text: &str) -> bool {
    shader(text).is_some_and(|w| w.eq_ignore_ascii_case("patch"))
}
