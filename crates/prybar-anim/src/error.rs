/// Why there is no animation, as a sentence for whoever wrote the spec.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// The spec is broken or asks for something the model lacks. `at` is
    /// the place in it, such as `keys[3]`.
    #[error("{at}: {problem}")]
    Spec { at: String, problem: String },
    #[error("{0}")]
    Limit(String),
    /// The model cannot be animated.
    #[error("{0}")]
    Model(String),
}

impl Error {
    pub(crate) fn spec(at: impl Into<String>, problem: impl Into<String>) -> Self {
        Error::Spec {
            at: at.into(),
            problem: problem.into(),
        }
    }
}
