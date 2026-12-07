use crate::texture::{normalize, patch_get};

/// Every VMT parameter whose value is a texture, across the shaders a
/// model or prop can use. A parameter a shader ignores still names a
/// file the material asks for, so it is listed rather than filtered.
const TEXTURE_PARAMS: &[&str] = &[
    "$basetexture",
    "$basetexture2",
    "$basetexture3",
    "$basetexture4",
    "$texture2",
    "$bumpmap",
    "$bumpmap2",
    "$normalmap",
    "$normalmap2",
    "$detail",
    "$detail2",
    "$envmap",
    "$envmapmask",
    "$envmapmask2",
    "$phongexponenttexture",
    "$phongwarptexture",
    "$lightwarptexture",
    "$selfillummask",
    "$selfillumtexture",
    "$blendmodulatetexture",
    "$iris",
    "$corneatexture",
    "$ambientoccltexture",
    "$emissiveblendtexture",
    "$emissiveblendbasetexture",
    "$emissiveblendflowtexture",
    "$fleshinteriortexture",
    "$fleshnormaltexture",
    "$fleshsubsurfacetexture",
    "$fleshcubetexture",
    "$fleshbordertexture1d",
    "$tintmasktexture",
    "$compress",
    "$stretch",
    "$bumpcompress",
    "$bumpstretch",
    "$hdrbasetexture",
    "$hdrcompressedtexture",
    "$dudvmap",
    "$refracttinttexture",
    "$flowmap",
    "$flow_noise_texture",
    "$displacementmap",
    "$masks1",
    "$masks2",
];

/// Normalized texture names the chain uses, once each, in param order.
pub(super) fn textures(chain: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (_, n) in named(chain) {
        if !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// Every texture parameter the chain sets, with its normalized value,
/// in param order. `env_cubemap` is the map's own cubemap and `_rt_*`
/// are render targets: neither is a file.
pub(crate) fn named(chain: &[String]) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    for &key in TEXTURE_PARAMS {
        let Some(v) = patch_get(chain, key) else {
            continue;
        };
        let n = normalize(&v);
        if !n.is_empty() && n != "env_cubemap" && !n.starts_with("_rt_") {
            out.push((key, n));
        }
    }
    out
}
