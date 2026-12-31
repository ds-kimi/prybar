use std::path::PathBuf;

/// Failures of the config store and the tool wrappers.
#[derive(Debug, thiserror::Error)]
pub enum ToolError {
    #[error("io error on {path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("invalid config {path}: {message}")]
    Config { path: PathBuf, message: String },
    #[error("no user config directory on this system")]
    NoConfigDir,
    #[error("unknown game `{0}`")]
    UnknownGame(String),
    #[error("game `{game}` has no {tool} path configured")]
    MissingTool { game: String, tool: &'static str },
    #[error("cannot start {exe}: {source}")]
    Spawn {
        exe: PathBuf,
        source: std::io::Error,
    },
    #[error("stopped after {0} seconds without an end")]
    Timeout(u64),
    #[error("cancelled")]
    Cancelled,
    #[error(
        "{0}: a .blend needs Blender. Install it or set PRYBAR_BLENDER to its program, or \
         export the model yourself (File > Export > glTF 2.0) and import the .glb"
    )]
    NoBlender(String),
    #[error("{0}")]
    NotSetUp(String),
    #[error("the clip could not be made: {0}")]
    Motion(String),
    /// A service was asked, and may have taken the order and the money.
    #[error("the clip could not be made: {0}")]
    Ordered(String),
    #[error("Blender could not export the file: {0}")]
    Blender(String),
}

impl ToolError {
    pub(crate) fn io(path: &std::path::Path, source: std::io::Error) -> Self {
        Self::Io {
            path: path.to_path_buf(),
            source,
        }
    }

    pub(crate) fn config(path: &std::path::Path, message: &str) -> Self {
        Self::Config {
            path: path.to_path_buf(),
            message: message.to_string(),
        }
    }
}
