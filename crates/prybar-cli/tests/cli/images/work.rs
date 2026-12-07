use super::s;
use crate::fixture::{json, model, prybar};
use crate::vtf_support;
use std::path::{Path, PathBuf};

/// `box.mdl` with its material `models/test/box` naming one 4x4 texture.
pub fn tree(tmp: &Path) -> PathBuf {
    let mdl = model(&tmp.join("game"), "box");
    let mats = tmp.join("game/materials/models/test");
    std::fs::create_dir_all(&mats).unwrap();
    let vmt = "VertexLitGeneric { $basetexture models/test/wood }";
    std::fs::write(mats.join("box.vmt"), vmt).unwrap();
    let vtf = vtf_support::vtf(5, 13, (4, 4), 1, &vtf_support::dxt1_red_blue());
    std::fs::write(mats.join("wood.vtf"), vtf).unwrap();
    mdl
}

pub fn extract(tmp: &Path, mdl: &Path) -> (PathBuf, serde_json::Value) {
    let work = tmp.join("work");
    let mut cmd = prybar(tmp);
    cmd.args(["skin", "extract", s(mdl), "-o", s(&work)]);
    (work, json(cmd, 0))
}

/// Edits every pixel of the first extracted PNG.
pub fn paint(extracted: &serde_json::Value, f: impl Fn(&mut image::Rgba<u8>)) {
    let png = PathBuf::from(extracted["files"][0]["file"].as_str().unwrap());
    let mut img = image::open(&png).unwrap().into_rgba8();
    img.pixels_mut().for_each(f);
    img.save(&png).unwrap();
}

/// `skin apply` in variant mode with `suffix`.
pub fn variant(tmp: &Path, work: &Path, out: &Path, suffix: &str) -> assert_cmd::Command {
    let mut cmd = prybar(tmp);
    cmd.args(["skin", "apply", s(work), "-o", s(out)]);
    cmd.args(["--mode", "variant", "--suffix", suffix]);
    cmd
}
