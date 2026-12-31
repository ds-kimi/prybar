use crate::ToolError;

/// Longer than any key; keeps a file pasted by mistake out of a request.
const MOST: usize = 512;

/// The user's key for a service. It comes from the environment only, and
/// nothing prints it.
#[derive(Clone)]
pub struct Key(pub(super) String);

impl std::fmt::Debug for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Key(hidden)")
    }
}

impl Key {
    pub fn from_env(name: &str) -> Result<Self, ToolError> {
        let set = std::env::var(name).unwrap_or_default();
        Self::new(&set).ok_or_else(|| {
            let why = format!("{name} is not set, or is no key: put your own API key in it");
            ToolError::NotSetUp(why)
        })
    }

    pub(super) fn new(text: &str) -> Option<Self> {
        let text = text.trim();
        let fine = (1..=MOST).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_graphic());
        fine.then(|| Key(text.to_owned()))
    }
}
