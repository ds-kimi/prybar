//! The encode settings the panel edits, and how they become the
//! service's `EncodeSettings` and flag edits.

use prybar_service::texture::{EncodeSettings, FlagEdit, FormatChoice};
use prybar_vtf::encode::{EIGHTBITALPHA, NORMAL, ONEBITALPHA};
use prybar_vtf::OutFormat;

use super::flags::FLAGS;
use super::Source;

/// Alpha flags follow the format, so the header never lies about it.
const ALPHA: u32 = ONEBITALPHA | EIGHTBITALPHA;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub format: FormatChoice,
    /// Minor version, 2 to 5.
    pub minor: u32,
    /// Full chain down to 1×1, or the full-size image only.
    pub mips: bool,
    pub normal: bool,
    /// Every flag bit but the alpha ones; bits without a toggle are kept.
    pub flags: u32,
    /// Resample a size that is not a power of two to the nearest one.
    pub resize: bool,
}

impl Default for Options {
    /// A fresh texture, as `prybar texture <image> -o out.vtf` makes.
    fn default() -> Self {
        Options {
            format: FormatChoice::Auto,
            minor: 4,
            mips: true,
            normal: false,
            flags: 0,
            resize: false,
        }
    }
}

impl Options {
    /// A VTF starts from its own settings so a re-save behaves the same in
    /// game; an image starts fresh.
    pub fn for_source(s: &Source) -> Options {
        let Some(h) = s.vtf.as_ref().map(|v| &v.header) else {
            return Options::default();
        };
        let format = match OutFormat::closest(h.format_id) {
            OutFormat::Dxt1 => FormatChoice::Dxt1,
            OutFormat::Dxt5 => FormatChoice::Dxt5,
            OutFormat::Bgr888 => FormatChoice::Bgr888,
            OutFormat::Bgra8888 => FormatChoice::Bgra8888,
        };
        Options {
            format,
            minor: h.minor.clamp(2, 5),
            mips: h.mips > 1,
            normal: h.flags & NORMAL != 0,
            flags: h.flags & !(ALPHA | NORMAL),
            resize: false,
        }
    }

    /// Everything spelled out, so the result never depends on a template.
    pub fn settings(&self) -> EncodeSettings {
        EncodeSettings {
            format: Some(self.format),
            version: Some(self.minor),
            mips: (!self.mips).then_some(1),
            normal: Some(self.normal),
            flags: self.flag_edit(),
            resize_pot: self.resize,
        }
    }

    /// The toggled flags and the normal bit, set or cleared: a flag-only
    /// save of a VTF changes these and keeps every other bit and byte.
    pub fn flag_edit(&self) -> FlagEdit {
        let hex = |b: u32| format!("{b:#x}");
        let bits = (0..32).map(|i| 1u32 << i);
        let toggled = FLAGS.iter().map(|f| f.value).chain([NORMAL]);
        let wanted = (self.flags & !ALPHA) | if self.normal { NORMAL } else { 0 };
        FlagEdit {
            set: bits.filter(|b| wanted & b != 0).map(hex).collect(),
            clear: toggled.filter(|b| wanted & b == 0).map(hex).collect(),
        }
    }
}
