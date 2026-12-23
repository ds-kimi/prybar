/// One word of a QC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub line: usize,
    /// Quoted words are never a command or a brace.
    pub quoted: bool,
}

impl Token {
    pub fn is(&self, word: &str) -> bool {
        !self.quoted && self.text.eq_ignore_ascii_case(word)
    }
}

/// The words of `text`, split as studiomdl's script reader does: `;`,
/// `#` and `//` start a comment, quotes keep spaces.
pub fn tokens(text: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let (mut rest, mut line) = (text, 1);
    while let Some(first) = rest.chars().next() {
        let taken = if first.is_whitespace() || first.is_control() {
            first.len_utf8()
        } else if rest.starts_with(['#', ';']) || rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            rest.find("*/").map_or(rest.len(), |end| end + 2)
        } else {
            let (word, taken) = word(rest);
            let (text, quoted) = (word.to_owned(), first == '"');
            out.push(Token { text, line, quoted });
            taken
        };
        line += rest[..taken].matches('\n').count();
        rest = &rest[taken..];
    }
    out
}

/// The word `text` starts with, and how many bytes it takes.
fn word(text: &str) -> (&str, usize) {
    if let Some(inner) = text.strip_prefix('"') {
        let end = inner.find('"').unwrap_or(inner.len());
        return (&inner[..end], (end + 2).min(text.len()));
    }
    let ends = |c: char| c.is_whitespace() || c.is_control() || c == ';';
    let end = text.find(ends).unwrap_or(text.len());
    (&text[..end], end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_comments_and_lines() {
        let text = "$body \"a b\" x.smd // no\n/* $no\n*/ {\n fps 30;no\n#no\n} \"open";
        let found = tokens(text);
        let words: Vec<_> = found.iter().map(|t| (t.text.as_str(), t.line)).collect();
        let want = [("$body", 1), ("a b", 1), ("x.smd", 1), ("{", 3)];
        assert_eq!(words[..4], want);
        assert_eq!(words[4..], [("fps", 4), ("30", 4), ("}", 6), ("open", 6)]);
        assert!(found[1].quoted && !found[1].is("a b"));
    }
}
