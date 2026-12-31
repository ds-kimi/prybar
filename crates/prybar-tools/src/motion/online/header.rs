use base64::Engine;

use super::Key;

impl Key {
    pub(super) fn bearer(&self) -> String {
        format!("Bearer {}", self.0)
    }

    /// As the name of a user without a password.
    pub(super) fn basic(&self) -> String {
        format!("Basic {}", self.encoded())
    }

    fn encoded(&self) -> String {
        base64::engine::general_purpose::STANDARD.encode(format!("{}:", self.0))
    }

    /// What a server said, fit to be shown: a server may repeat what it got.
    pub(super) fn hide(&self, said: &str) -> String {
        let said = said.replace(&self.0, "***").replace(&self.encoded(), "***");
        let plain = said.chars().map(|c| if c.is_control() { ' ' } else { c });
        plain.take(300).collect()
    }
}
