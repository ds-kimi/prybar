//! Header facts of the textures a material names.

use super::{alpha, SkinTexture};
use crate::texture::{flag_names, Sources};
use prybar_vtf::Header;
use serde::{Deserialize, Serialize};

/// What a replacement must match to behave like the original in game.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VtfFacts {
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub version: String,
    pub flags: u32,
    pub flag_names: Vec<String>,
    pub mips: u8,
    /// Above 1 for animated textures, cubemaps and volumes: those are
    /// never re-encoded.
    pub frames: u32,
    pub faces: u32,
    pub depth: u32,
}

/// The texture `name` (normalized, no extension) as `param` of `chain`.
pub fn texture(sources: &Sources, chain: &[String], param: &str, name: &str) -> SkinTexture {
    let mut t = SkinTexture {
        param: param.to_owned(),
        path: format!("materials/{name}.vtf"),
        alpha_role: alpha::role(chain, param),
        ..Default::default()
    };
    match sources.read(&t.path) {
        Ok(Some(f)) => {
            match Header::parse(&f.bytes) {
                Ok(h) => t.vtf = Some(facts(&h)),
                Err(e) => t.error = Some(format!("unreadable VTF: {e}")),
            }
            (t.found_in, t.place) = (Some(f.location), Some(f.place));
        }
        Ok(None) => t.error = Some("not found".into()),
        Err(e) => t.error = Some(e.to_string()),
    }
    t
}

pub fn facts(h: &Header) -> VtfFacts {
    VtfFacts {
        width: h.width,
        height: h.height,
        format: prybar_vtf::format_name(h.format_id).to_owned(),
        version: format!("7.{}", h.minor),
        flags: h.flags,
        flag_names: flag_names(h.flags),
        mips: h.mips.max(1),
        frames: h.frames,
        faces: h.faces,
        depth: h.depth,
    }
}
