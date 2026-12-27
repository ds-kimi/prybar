//! Which words of a VMT are quoted.

/// Whether the word at `start` is inside quotes: an odd number of them
/// before it on its line. The one right before it may close another word,
/// as in `"$basetexture"models/a`.
pub fn quoted(text: &str, start: usize) -> bool {
    let line = text[..start].rfind('\n').map_or(0, |i| i + 1);
    text[line..start].matches('"').count() % 2 == 1
}

#[cfg(test)]
mod tests {
    use super::super::set;
    use crate::texture::vmt::value;

    /// KeyValues needs no space after a closing quote: a bare word there
    /// is not quoted by the quote before it.
    #[test]
    fn bare_words_touching_a_quote_are_not_quoted() {
        let vmt = "VertexLitGeneric\n{\n\t\"$basetexture\"models/old\n\t\"$a\" \"1\"$b 2\n}\n";
        let out = set(vmt, "$basetexture", Some("my skin")).unwrap();
        assert_eq!(value(&out, "$basetexture").as_deref(), Some("my skin"));
        let out = set(vmt, "$b", None).unwrap();
        assert_eq!(out, vmt.replace("$b 2", ""));
        assert_eq!(value(&out, "$a").as_deref(), Some("1"));
    }
}
