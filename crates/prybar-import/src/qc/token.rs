use std::sync::Arc;

/// One word of a QC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub line: usize,
    /// The file it is in.
    pub file: Arc<str>,
    /// Quoted words are never a command or a brace.
    pub quoted: bool,
}

impl Token {
    pub fn is(&self, word: &str) -> bool {
        !self.quoted && self.text.eq_ignore_ascii_case(word)
    }

    /// `file line n`.
    pub fn at(&self) -> String {
        format!("{} line {}", self.file, self.line)
    }

    /// Whether both stand on one line.
    pub fn beside(&self, other: &Token) -> bool {
        self.line == other.line && self.file == other.file
    }
}
