//! KeyValues words: quoted or bare, braces, and `[...]` conditions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok<'a> {
    Word(&'a str),
    Open,
    Close,
    /// A platform condition such as `$WIN32` or `!$X360 && !$PS3`.
    Cond(&'a str),
}

/// Every word of `text`; `//` comments outside quotes are dropped.
pub fn tokens(text: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim_start();
        while !rest.is_empty() && !rest.starts_with("//") {
            let (tok, tail) = word(rest);
            out.push(tok);
            rest = tail.trim_start();
        }
    }
    out
}

/// The first word of `rest` (not empty, no leading space) and what
/// follows. Braces are words even when stuck to another
/// (`VertexLitGeneric{`). A bare `[...]` run is one word: a condition
/// when it names a `$` symbol, otherwise an unquoted vector value.
fn word(rest: &str) -> (Tok<'_>, &str) {
    if let Some(q) = rest.strip_prefix('"') {
        let (w, tail) = q.split_once('"').unwrap_or((q, ""));
        return (Tok::Word(w), tail);
    }
    if let Some(tail) = rest.strip_prefix('{') {
        return (Tok::Open, tail);
    }
    if let Some(tail) = rest.strip_prefix('}') {
        return (Tok::Close, tail);
    }
    if rest.starts_with('[') {
        let end = rest.find(']').map_or(rest.len(), |i| i + 1);
        let (w, tail) = rest.split_at(end);
        let inner = w.trim_start_matches('[').trim_end_matches(']');
        let tok = if inner.contains('$') {
            Tok::Cond(inner)
        } else {
            Tok::Word(w)
        };
        return (tok, tail);
    }
    let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '"' | '{' | '}'));
    // A comment can follow a bare word without a space (`1// note`).
    let end = end.into_iter().chain(rest.find("//")).min();
    let (w, tail) = rest.split_at(end.unwrap_or(rest.len()));
    (Tok::Word(w), tail)
}
