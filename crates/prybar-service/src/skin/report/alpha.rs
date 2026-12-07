//! What a texture's alpha channel means to the material, from the VMT
//! keys that give it a job.

use super::AlphaRole;
use crate::texture::{patch_get, truthy};

/// Parameters whose texture is the colour people paint.
pub fn is_base(param: &str) -> bool {
    matches!(param, "$basetexture" | "$basetexture2" | "$iris")
}

/// The role of the alpha of the texture `param` names in `chain`.
/// Bump map alpha is the phong mask under `$phong` unless the base
/// texture holds it; every other map's alpha is not interpreted here.
pub fn role(chain: &[String], param: &str) -> AlphaRole {
    let on = |k: &str| patch_get(chain, k).is_some_and(|v| truthy(&v));
    match param {
        "$basetexture" | "$basetexture2" => base(chain, &on),
        "$bumpmap" | "$normalmap" if on("$normalmapalphaenvmapmask") => AlphaRole::EnvmapMask,
        "$bumpmap" | "$normalmap" if on("$phong") && !on("$basemapalphaphongmask") => {
            AlphaRole::PhongMask
        }
        "$bumpmap" | "$normalmap" => AlphaRole::None,
        _ => AlphaRole::Unknown,
    }
}

/// Base texture alpha, in the order the shaders give it a meaning:
/// cutting the surface wins over masks.
fn base(chain: &[String], on: &dyn Fn(&str) -> bool) -> AlphaRole {
    let has_mask = patch_get(chain, "$selfillummask").is_some_and(|v| !v.trim().is_empty());
    if on("$translucent") {
        AlphaRole::Transparency
    } else if on("$alphatest") {
        AlphaRole::Alphatest
    } else if on("$basealphaenvmapmask") {
        AlphaRole::EnvmapMask
    } else if on("$basemapalphaphongmask") {
        AlphaRole::PhongMask
    } else if on("$selfillum") && !has_mask {
        AlphaRole::SelfillumMask
    } else if on("$blendtintbybasealpha") {
        AlphaRole::Unknown
    } else {
        AlphaRole::None
    }
}
