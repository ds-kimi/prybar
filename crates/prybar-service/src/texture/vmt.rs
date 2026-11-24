//! Just enough VMT (KeyValues text) to read texture keys and flags.

/// The `$basetexture` value, or the `include` target of a patch material
/// as `Err` so the caller can follow it once.
pub fn base_texture(text: &str) -> Option<Result<String, String>> {
    match value(text, "$basetexture") {
        Some(v) => Some(Ok(v)),
        None => value(text, "include").map(Err),
    }
}

/// Whether any of `keys` is set to a non-zero value (`$alphatest 1`).
pub fn flag(text: &str, keys: &[&str]) -> bool {
    keys.iter()
        .any(|k| value(text, k).is_some_and(|v| v.trim() != "0"))
}

/// The value of the first `key` (case-insensitive). Words are read as
/// KeyValues pairs, so a key named as another key's value (a proxy's
/// `animatedtexturevar $basetexture`) is not mistaken for it; a word
/// followed by `{` names a block and its contents are read as pairs too.
/// `//` comments are dropped.
pub fn value(text: &str, key: &str) -> Option<String> {
    let mut tokens = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .flat_map(|l| split(l).into_iter());
    while let Some(k) = tokens.next() {
        if matches!(k, "{" | "}") {
            continue;
        }
        match tokens.next() {
            None => break,
            Some("{" | "}") => continue,
            Some(v) if k.eq_ignore_ascii_case(key) => return Some(v.to_owned()),
            Some(_) => {}
        }
    }
    None
}

/// Quoted or bare words of one line. Braces are words of their own even
/// when stuck to another (`VertexLitGeneric{`), and platform conditions
/// (`[$WIN32]`) are dropped so they do not shift key/value pairs.
fn split(line: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = line.trim_start();
    while !rest.is_empty() {
        let (tok, tail) = if let Some(q) = rest.strip_prefix('"') {
            q.split_once('"').unwrap_or((q, ""))
        } else if rest.starts_with(['{', '}']) {
            rest.split_at(1)
        } else {
            let end = rest.find(|c: char| c.is_whitespace() || matches!(c, '"' | '{' | '}'));
            rest.split_at(end.unwrap_or(rest.len()))
        };
        if !(tok.starts_with('[') && tok.ends_with(']')) {
            out.push(tok);
        }
        rest = tail.trim_start();
    }
    out
}
