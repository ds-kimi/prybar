//! A drawable model with a green texture next to it and a red one in
//! an override folder.

use super::tree::{mdl, model, write};
use std::path::{Path, PathBuf};

/// The temp folder, the model argument and the override folder.
pub fn setup() -> (tempfile::TempDir, String, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let (root, over) = (tmp.path().join("game"), tmp.path().join("over"));
    trees(&root, &over);
    let arg = root
        .join("models/test/box.mdl")
        .to_string_lossy()
        .into_owned();
    (tmp, arg, over)
}

fn vtf(rgb: [u8; 3]) -> Vec<u8> {
    let img = prybar_vtf::Image {
        width: 4,
        height: 4,
        rgba: [rgb[0], rgb[1], rgb[2], 255].repeat(16),
    };
    let o = prybar_vtf::EncodeOptions::new(prybar_vtf::OutFormat::Bgr888);
    prybar_vtf::encode(&img, &o).unwrap()
}

fn trees(root: &Path, over: &Path) {
    write(root, "models/test/box.mdl", &model(None));
    // The test model's vertices lie on a line, so nothing would be
    // drawn: four of them become a 10-unit square in the XZ plane.
    let mut vvd = mdl::geometry::vvd();
    let corners = [
        [0.0f32, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [0.0, 0.0, 10.0],
        [10.0, 0.0, 10.0],
    ];
    for (i, c) in corners.iter().enumerate() {
        let at = 64 + i * 48 + 16;
        let bytes: Vec<u8> = c.iter().flat_map(|v| v.to_le_bytes()).collect();
        vvd[at..at + 12].copy_from_slice(&bytes);
    }
    write(root, "models/test/box.vvd", &vvd);
    write(root, "models/test/box.dx90.vtx", &mdl::geometry::vtx());
    let vmt = "VertexLitGeneric { $basetexture models/test/wood }";
    write(root, "materials/models/test/box.vmt", vmt.as_bytes());
    write(root, "materials/models/test/wood.vtf", &vtf([0, 255, 0]));
    write(over, "materials/models/test/wood.vtf", &vtf([255, 0, 0]));
}
