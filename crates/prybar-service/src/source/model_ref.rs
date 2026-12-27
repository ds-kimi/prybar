use std::path::PathBuf;

/// A model argument as typed by the user or agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelRef {
    Path(PathBuf),
    /// `inner` is `/`-separated; it may name one model, a folder or a
    /// wildcard pattern.
    Packed {
        package: PathBuf,
        inner: String,
    },
}

const PACKAGE_EXTS: [&str; 4] = [".vpk:", ".gma:", ".apk:", ".hfs:"];

impl ModelRef {
    /// Splits at the first `<package ext>:`; a bare `:` cannot be used
    /// because Windows paths start with `C:`.
    pub fn parse(arg: &str) -> Self {
        let lower = arg.to_ascii_lowercase();
        let at = PACKAGE_EXTS
            .iter()
            .filter_map(|ext| lower.find(ext).map(|i| i + ext.len() - 1))
            .min();
        match at {
            Some(i) => Self::Packed {
                package: PathBuf::from(&arg[..i]),
                inner: arg[i + 1..].replace('\\', "/"),
            },
            None => Self::Path(PathBuf::from(arg)),
        }
    }

    /// `arg` with its file or package made absolute, for a record read
    /// again later from another working folder (`skin.json`).
    pub fn absolute(arg: &str) -> String {
        let abs = |p: &PathBuf| std::path::absolute(p).unwrap_or_else(|_| p.clone());
        match Self::parse(arg) {
            Self::Path(p) => abs(&p).to_string_lossy().into_owned(),
            Self::Packed { package, inner } => {
                format!("{}:{inner}", abs(&package).to_string_lossy())
            }
        }
    }

    /// Whether the file, or the package it names, is on disk.
    pub fn exists(&self) -> bool {
        match self {
            Self::Path(file) | Self::Packed { package: file, .. } => file.exists(),
        }
    }
}
