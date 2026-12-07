//! Every choice the encode panel offers, with the one line its tooltip
//! says. Flag names follow the VDC VTF page and VTFEdit.

use prybar_service::texture::FormatChoice;

pub struct Choice<T> {
    pub id: &'static str,
    pub label: &'static str,
    pub value: T,
    pub tip: &'static str,
}

const fn c<T>(id: &'static str, label: &'static str, value: T, tip: &'static str) -> Choice<T> {
    Choice {
        id,
        label,
        value,
        tip,
    }
}

pub const FORMATS: [Choice<FormatChoice>; 5] = [
    c(
        "pb-tex-ed-auto",
        "Auto",
        FormatChoice::Auto,
        "DXT1 when every pixel is opaque, DXT5 when the image has transparency",
    ),
    c(
        "pb-tex-ed-dxt1",
        "DXT1",
        FormatChoice::Dxt1,
        "Smallest file, no alpha: most opaque textures",
    ),
    c(
        "pb-tex-ed-dxt5",
        "DXT5",
        FormatChoice::Dxt5,
        "Compressed with a smooth alpha channel: transparency and masks",
    ),
    c(
        "pb-tex-ed-bgr888",
        "BGR888",
        FormatChoice::Bgr888,
        "Uncompressed colors, no alpha: no artifacts, six times larger than DXT1",
    ),
    c(
        "pb-tex-ed-bgra8888",
        "BGRA8888",
        FormatChoice::Bgra8888,
        "Uncompressed with alpha: every pixel kept exactly",
    ),
];

pub const VERSIONS: [Choice<u32>; 4] = [
    c(
        "pb-tex-ed-v2",
        "7.2",
        2,
        "VTF 7.2: the oldest every Source game reads",
    ),
    c("pb-tex-ed-v3", "7.3", 3, "VTF 7.3: adds the resource list"),
    c(
        "pb-tex-ed-v4",
        "7.4",
        4,
        "VTF 7.4: what Garry's Mod and most Source 2013 games ship",
    ),
    c(
        "pb-tex-ed-v5",
        "7.5",
        5,
        "VTF 7.5: newer branches (Alien Swarm, Portal 2, CS:GO)",
    ),
];

pub const FLAGS: [Choice<u32>; 10] = [
    c(
        "pb-tex-ed-point",
        "Point sample",
        0x1,
        "No filtering: hard square texels, for pixel art and lookup maps",
    ),
    c(
        "pb-tex-ed-trilinear",
        "Trilinear",
        0x2,
        "Blends between mip levels so a texture never pops with distance",
    ),
    c(
        "pb-tex-ed-clamp-s",
        "Clamp S",
        0x4,
        "Stops the texture repeating left to right",
    ),
    c(
        "pb-tex-ed-clamp-t",
        "Clamp T",
        0x8,
        "Stops the texture repeating top to bottom",
    ),
    c(
        "pb-tex-ed-aniso",
        "Anisotropic",
        0x10,
        "Sharper at grazing angles, like a floor seen far away",
    ),
    c(
        "pb-tex-ed-hint-dxt5",
        "Hint DXT5",
        0x20,
        "Tells tools this texture wants DXT5 when compressed again",
    ),
    c(
        "pb-tex-ed-no-mip",
        "No mip",
        0x100,
        "The game uses only the full-size image: HUD art and sprites",
    ),
    c(
        "pb-tex-ed-no-lod",
        "No LOD",
        0x200,
        "The texture-quality setting never shrinks it",
    ),
    c(
        "pb-tex-ed-all-mips",
        "All mips",
        0x400,
        "Keeps the smallest mips loaded even on low settings",
    ),
    c(
        "pb-tex-ed-ssbump",
        "SSBump",
        0x8000000,
        "A self-shadowed bump map, not a plain normal map",
    ),
];

const OTHERS: [(&str, &str); 5] = [
    (
        "pb-tex-ed-mips",
        "Write the full mip chain, so the texture stays smooth at a distance",
    ),
    (
        "pb-tex-ed-normal",
        "Treat as a normal map: mips are filtered as directions, not colors",
    ),
    (
        "pb-tex-ed-resize",
        "Resample to the nearest power of two; the engine needs one",
    ),
    ("pb-tex-side-source", "Show the file as opened"),
    (
        "pb-tex-side-out",
        "Show the VTF these settings make, compression and all",
    ),
];

/// The tooltip for a panel chip; ids outside the panel get a generic line.
pub fn tip(id: &str) -> &'static str {
    let formats = FORMATS.iter().map(|x| (x.id, x.tip));
    let versions = VERSIONS.iter().map(|x| (x.id, x.tip));
    let flags = FLAGS.iter().map(|x| (x.id, x.tip));
    formats
        .chain(versions)
        .chain(flags)
        .chain(OTHERS)
        .find(|(k, _)| *k == id)
        .map_or("Change how the texture is encoded", |(_, t)| t)
}
