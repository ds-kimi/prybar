//! KeyValues words: quoted or bare, braces, and `[...]` conditions.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tok<'a> {
    Word(&'a str),
    /// The brace itself, so an editor knows where a block starts or ends.
    Open(&'a str),
    Close(&'a str),
    /// A platform condition such as `$WIN32` or `!$X360 && !$PS3`.
    Cond(&'a str),
}

/// Every word of `text`; `//` comments outside quotes are dropped.
pub fn tokens(text: &str) -> Vec<Tok<'_>> {
    let mut out = Vec::new();
    // Editors on Windows may save a byte order mark before the shader.
    for line in text.trim_start_matches('\u{feff}').lines() {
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
        return (Tok::Open(&rest[..1]), tail);
    }
    if let Some(tail) = rest.strip_prefix('}') {
        return (Tok::Close(&rest[..1]), tail);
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
    let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '"' | '{' | '}' | '['));
    // A comment can follow a bare word without a space (`1// note`).
    let end = end.into_iter().chain(rest.find("//")).min();
    let (w, tail) = rest.split_at(end.unwrap_or(rest.len()));
    (Tok::Word(w), tail)
}

/// A flag value as Source reads it: a number whose integer part is not
/// 0 (material flags are ints, `0.5` truncates to 0). Text, an empty
/// value or `0.0` leave the flag off.
pub fn truthy(value: &str) -> bool {
    value.trim().parse::<f32>().is_ok_and(|x| x.trunc() != 0.0)
}

/// Evaluates a condition for the PC build: `||` of `&&` of possibly
/// negated symbols, where only `$WIN32` / `$WINDOWS` hold.
pub fn on_pc(cond: &str) -> bool {
    cond.split("||").any(|all| {
        all.split("&&").all(|term| {
            let term = term.trim();
            let (neg, sym) = match term.strip_prefix('!') {
                Some(s) => (true, s.trim()),
                None => (false, term),
            };
            let set = ["$WIN32", "$WINDOWS"]
                .iter()
                .any(|s| sym.eq_ignore_ascii_case(s));
            set != neg
        })
    })
}
