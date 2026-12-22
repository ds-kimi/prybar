/// Why a file cannot be imported, as a sentence for the user.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Broken, or not a glTF.
    #[error("{0}")]
    Invalid(String),
    /// Readable, but studiomdl could not compile it.
    #[error("{0}")]
    Limit(String),
}

impl Error {
    pub(crate) fn invalid(why: impl Into<String>) -> Self {
        Error::Invalid(why.into())
    }
}
