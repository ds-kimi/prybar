use crate::{Cursor, Result};

impl Cursor<'_> {
    /// A NUL-terminated name from a format older than UTF-8. Old community
    /// packages carry names in the packer's ANSI code page, and one such
    /// name must not make the whole archive unreadable, so bytes that are
    /// not UTF-8 are read as Latin-1, which maps every byte to a char.
    pub fn text(&mut self, max: usize) -> Result<String> {
        let raw = self.reader.cstr_bytes(self.pos, max)?;
        self.pos += raw.len() + 1;
        Ok(match std::str::from_utf8(raw) {
            Ok(s) => s.to_owned(),
            Err(_) => raw.iter().map(|&b| char::from(b)).collect(),
        })
    }
}
