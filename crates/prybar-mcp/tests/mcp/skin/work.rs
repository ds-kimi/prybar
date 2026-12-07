use crate::client::{call, Client};
use crate::model::model;
use crate::vtf_support;
use serde_json::{json, Value};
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

/// Extracts `mdl` into `tmp/work`; returns the folder and the first PNG.
pub async fn extract(c: &Client, tmp: &Path, mdl: &Path) -> (PathBuf, PathBuf) {
    let work = tmp.join("work");
    let (err, v) = call(c, "extract_skins", json!({ "model": mdl, "out": work })).await;
    assert!(!err, "{v}");
    (work, PathBuf::from(v["files"][0]["file"].as_str().unwrap()))
}

/// Makes the PNG greener so `skin_status` sees a change.
pub fn paint(png: &Path) {
    let mut img = image::open(png).unwrap().into_rgba8();
    img.pixels_mut().for_each(|p| p[1] = 255);
    img.save(png).unwrap();
}

pub fn kind(v: &Value) -> &str {
    v["kind"].as_str().unwrap_or("")
}
