//! A synthetic game tree around the v49 test model from prybar-mdl:
//! material `box` under `$cdmaterials models/test/`, one mesh.

#[path = "../../../prybar-mdl/tests/common/mod.rs"]
pub mod mdl;

use std::path::Path;

/// The test model, with one `$includemodel` when `include` is set.
pub fn model(include: Option<&str>) -> Vec<u8> {
    let mut buf = mdl::build();
    if let Some(path) = include {
        mdl::put(&mut buf, &[(336, 1), (340, 1700), (1700, 20), (1704, 40)]);
        buf[1720..1723].copy_from_slice(b"inc");
        buf[1740..1740 + path.len()].copy_from_slice(path.as_bytes());
    }
    buf
}

pub fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

/// `box.mdl` (including `inc.mdl`, which includes it back), its
/// geometry, a patch VMT in odd case over a base VMT, and one of the two
/// textures it names. `$bumpmap models/test/wood_n` is left missing.
pub fn tree(root: &Path) {
    write(
        root,
        "models/test/box.mdl",
        &model(Some("models/test/inc.mdl")),
    );
    write(root, "models/test/box.vvd", &mdl::geometry::vvd());
    write(root, "models/test/box.dx90.vtx", &mdl::geometry::vtx());
    write(
        root,
        "models/test/inc.mdl",
        &model(Some("models\\test\\BOX.mdl")),
    );
    write(root, "models/test/inc.vvd", &mdl::geometry::vvd());
    write(root, "models/test/inc.dx90.vtx", &mdl::geometry::vtx());
    let patch = "patch { include \"materials/models/test/base.vmt\" \
                 insert { $bumpmap \"models/test/wood_n\" } }";
    write(root, "Materials/Models/Test/BOX.vmt", patch.as_bytes());
    let base = "VertexLitGeneric { $basetexture \"Models\\Test\\WOOD\" \
                $envmap env_cubemap $detail _rt_fullframefb }";
    write(root, "Materials/Models/Test/base.vmt", base.as_bytes());
    write(root, "Materials/Models/Test/wood.vtf", b"VTF\0");
}
