//! VTF flag names, as the VDC VTF page and VTFEdit spell them, so people
//! and agents edit flags by name instead of by bit.

use crate::{Result, ServiceError};
use serde::Deserialize;

const NAMES: [(&str, u32); 25] = [
    ("point_sample", 0x1),
    ("trilinear", 0x2),
    ("clamp_s", 0x4),
    ("clamp_t", 0x8),
    ("anisotropic", 0x10),
    ("hint_dxt5", 0x20),
    ("pwl_corrected", 0x40),
    ("normal", 0x80),
    ("no_mip", 0x100),
    ("no_lod", 0x200),
    ("all_mips", 0x400),
    ("procedural", 0x800),
    ("one_bit_alpha", 0x1000),
    ("eight_bit_alpha", 0x2000),
    ("envmap", 0x4000),
    ("render_target", 0x8000),
    ("depth_render_target", 0x10000),
    ("no_debug_override", 0x20000),
    ("single_copy", 0x40000),
    ("pre_srgb", 0x80000),
    ("no_depth_buffer", 0x800000),
    ("clamp_u", 0x2000000),
    ("vertex_texture", 0x4000000),
    ("ssbump", 0x8000000),
    ("border", 0x20000000),
];

/// Flags to turn on and off, by name (`no_lod`, `NOLOD`, `clamp-s`) or
/// number (`0x200`, `512`). Clearing wins over setting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct FlagEdit {
    #[serde(default)]
    pub set: Vec<String>,
    #[serde(default)]
    pub clear: Vec<String>,
}

impl FlagEdit {
    pub fn is_empty(&self) -> bool {
        self.set.is_empty() && self.clear.is_empty()
    }

    /// `flags` with the edit applied; an unknown name is a usage error
    /// that lists the known ones.
    pub fn apply(&self, flags: u32) -> Result<u32> {
        let bits = |names: &[String]| names.iter().try_fold(0, |acc, n| Ok(acc | bit(n)?));
        Ok((flags | bits(&self.set)?) & !bits(&self.clear)?)
    }
}

fn bit(name: &str) -> Result<u32> {
    let n = name.trim();
    let num = match n.strip_prefix("0x").or(n.strip_prefix("0X")) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => n.parse().ok(),
    };
    let squash = |s: &str| s.replace(['_', '-', ' '], "").to_ascii_lowercase();
    let named = NAMES.iter().find(|(k, _)| squash(k) == squash(n));
    num.or(named.map(|&(_, b)| b)).ok_or_else(|| {
        let known: Vec<&str> = NAMES.iter().map(|(k, _)| *k).collect();
        ServiceError::Usage(format!(
            "unknown VTF flag {n:?}; known: {}",
            known.join(", ")
        ))
    })
}

/// Names of the bits set in `flags`; bits without a name show as hex.
pub fn names(flags: u32) -> Vec<String> {
    (0..32)
        .map(|i| 1u32 << i)
        .filter(|b| flags & b != 0)
        .map(|b| match NAMES.iter().find(|&&(_, v)| v == b) {
            Some((k, _)) => (*k).to_owned(),
            None => format!("{b:#x}"),
        })
        .collect()
}
