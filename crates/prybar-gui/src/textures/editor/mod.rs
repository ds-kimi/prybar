//! A lone texture on the Textures screen: the source pixels, the encode
//! settings, and the VTF they make, encoded off the UI thread. Every
//! write goes through `prybar_service::texture`, as the CLI and MCP do.

mod bar;
mod edit;
mod encode;
mod flags;
mod options;
mod panel;
mod save;
mod show;
mod source;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::Task;

pub use bar::{actions, facts, sides};
pub use flags::tip as flag_tip;
pub use options::Options;
pub use panel::panel;
pub use source::{is_texture, probe, start, Source};

/// Which picture the preview shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Side {
    #[default]
    Source,
    Compressed,
}

/// The VTF the settings make, kept whole so it can be saved as shown.
pub struct Output {
    pub bytes: Arc<Vec<u8>>,
    pub vtf: prybar_vtf::Vtf,
    pub format: &'static str,
    pub resized_from: Option<[u32; 2]>,
    /// What the format drops, said once instead of shown as a surprise.
    pub notes: Vec<String>,
}

#[derive(Default)]
pub enum Encoding {
    #[default]
    Idle,
    Busy,
    Done(Arc<Output>),
    Failed(String),
    Cancelled,
}

#[derive(Default)]
pub struct Editor {
    pub path: PathBuf,
    pub source: Option<Arc<Source>>,
    pub options: Options,
    pub side: Side,
    pub encoding: Encoding,
    /// The last save, or why it failed: (text, failed).
    pub saved: Option<(String, bool)>,
    /// Dropping it cancels: the answer of a stale encode never lands.
    job: Option<Task<()>>,
}

impl Editor {
    pub fn new(path: &Path) -> Editor {
        Editor {
            path: path.to_owned(),
            ..Editor::default()
        }
    }

    pub fn busy(&self) -> bool {
        matches!(self.encoding, Encoding::Busy)
    }

    pub fn output(&self) -> Option<&Arc<Output>> {
        match &self.encoding {
            Encoding::Done(o) => Some(o),
            _ => None,
        }
    }
}

/// Bytes as people read them.
pub fn size(bytes: u64) -> String {
    match bytes {
        b if b >= 1 << 20 => format!("{:.1} MB", b as f64 / (1u64 << 20) as f64),
        b if b >= 1 << 10 => format!("{:.0} KB", b as f64 / 1024.0),
        b => format!("{b} B"),
    }
}
