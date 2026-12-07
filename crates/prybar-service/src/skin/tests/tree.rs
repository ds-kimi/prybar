//! The fixture's game files: a shared texture, a patch VMT, a material
//! packed in a VPK and one (`glass`) whose VMT is missing.

use crate::texture::Sources;
use prybar_vtf::{EncodeOptions, Image, OutFormat};
use std::path::{Path, PathBuf};

const T: &str = "materials/models/t/";

/// An 8x8 texture of one colour with alpha 200 in the top row.
pub fn vtf(rgb: [u8; 3], format: OutFormat) -> Vec<u8> {
    let mut rgba = [rgb[0], rgb[1], rgb[2], 255].repeat(64);
    for px in rgba.chunks_mut(4).take(8) {
        px[3] = 200;
    }
    let img = Image {
        width: 8,
        height: 8,
        rgba,
    };
    prybar_vtf::encode(&img, &EncodeOptions::new(format)).unwrap()
}

fn put(root: &Path, rel: &str, bytes: &[u8]) {
    let p = root.join(T).join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, bytes).unwrap();
}

/// Game folder `g1` (loose files) and `g2` (a VPK holding `b`), the
/// sources searching both, and `g1`.
pub fn tree(tmp: &Path) -> (Sources, PathBuf) {
    let (g1, g2, pak) = (tmp.join("g1"), tmp.join("g2"), tmp.join("pak"));
    let a = "VertexLitGeneric { $basetexture models/t/shared $bumpmap models/t/a_n $phong 1 }";
    put(&g1, "a.vmt", a.as_bytes());
    let a2 = "VertexLitGeneric { $basetexture \"models/t/shared\" $translucent 1 }";
    put(&g1, "a2.vmt", a2.as_bytes());
    let alt = "patch { include materials/models/t/b.vmt replace { $basetexture models/t/b_alt } }";
    put(&g1, "b_alt.vmt", alt.as_bytes());
    put(&g1, "shared.vtf", &vtf([0, 0, 255], OutFormat::Bgra8888));
    put(&g1, "a_n.vtf", &vtf([128, 128, 255], OutFormat::Bgra8888));
    packed(&pak, &g2);
    (Sources::games(&[g1.clone(), g2]), g1)
}

/// `b` (a VMT with a comment) and `b_alt.vtf`, packed into `g2`.
fn packed(pak: &Path, g2: &Path) {
    let b = "// stock\nVertexLitGeneric\n{\n\t$basetexture models/t/b\n\t$basealphaenvmapmask 1\n\t$envmap env_cubemap\n}\n";
    put(pak, "b.vmt", b.as_bytes());
    put(pak, "b.vtf", &vtf([0, 255, 0], OutFormat::Bgra8888));
    put(pak, "b_alt.vtf", &vtf([255, 255, 0], OutFormat::Dxt1));
    std::fs::create_dir_all(g2).unwrap();
    let req = crate::ops::PackRequest {
        src: pak.to_owned(),
        out: g2.join("pak01_dir.vpk"),
        vpk_version: 2,
        chunk_size: None,
    };
    crate::ops::pack(&req).unwrap();
}
