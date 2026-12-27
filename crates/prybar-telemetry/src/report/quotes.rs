//! Quoted text is usually a model, material or file name, so it goes.

/// Replaces every quoted span. An apostrophe inside a word is not a quote.
pub fn unquote(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let (mut rest, mut before) = (text, ' ');
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        let apostrophe = c == '\'' && before.is_alphanumeric();
        if matches!(c, '"' | '\'' | '`') && !apostrophe {
            out.push_str("<redacted>");
            rest = &rest[closing(rest, c)..];
        } else {
            out.push(c);
        }
        before = c;
    }
    out
}

/// Where the span ends. With no closing quote, or an escaped one that may
/// or may not close it, the rest of the text goes: better too much than a
/// name.
fn closing(rest: &str, quote: char) -> usize {
    let mut escaped = false;
    for (i, c) in rest.char_indices() {
        let end = i + c.len_utf8();
        let next = rest[end..].chars().next();
        let apostrophe = quote == '\'' && next.is_some_and(char::is_alphanumeric);
        if c == quote && escaped {
            break;
        }
        if c == quote && !apostrophe {
            return end;
        }
        escaped = c == '\\' && !escaped;
    }
    rest.len()
}
