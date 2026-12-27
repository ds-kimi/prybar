//! Regenerates the committed seed corpus from our own writers and the
//! synthetic test builders, so seeds never contain game assets.
//! Run from `fuzz/`: `cargo run --example seeds`.

#[path = "../../../crates/prybar-mdl/tests/anim/fixture/mod.rs"]
mod anim_fixture;
mod ansi;
#[path = "../../../crates/prybar-mdl/tests/flex/fixture.rs"]
mod flex_fixture;
mod gltf;
#[path = "../../../crates/prybar-hfs/tests/support/mod.rs"]
mod hfs_support;
#[path = "../../../crates/prybar-mdl/tests/common/mod.rs"]
mod mdl_common;
mod packs;
#[path = "../../../crates/prybar-mdl/tests/phy/fixture.rs"]
mod phy_fixture;
#[path = "../../../crates/prybar-vtf/tests/support/mod.rs"]
mod vtf_support;

use std::path::Path;

fn save(format: &str, name: &str, data: &[u8]) {
    let dir = Path::new("corpus").join(format);
    std::fs::create_dir_all(&dir).expect("create corpus dir");
    std::fs::write(dir.join(name), data).expect("write seed");
}

fn main() {
    for (name, data) in packs::vpks() {
        save("vpk", &name, &data);
    }
    save("gma", "addon.gma", &packs::gma());
    save("gma", "ansi.gma", &ansi::gma());
    save("apk", "one.apk", &packs::apk());
    let hfs = hfs_support::build(&[("a.txt", b"hello"), ("d/b.bin", b"\x01\x02")]);
    save("hfs", "two.hfs", &hfs);
    save("mdl", "v49.mdl", &mdl_common::build());
    save("mdl", "anim.mdl", &anim_fixture::build(false));
    let mdl = anim_fixture::build(true);
    let mut split = (mdl.len() as u16).to_le_bytes().to_vec();
    split.extend(mdl.iter().chain(&anim_fixture::ani()));
    save("mdl_ani", "anim.bin", &split);
    save("mdl", "flex.mdl", &flex_fixture::build());
    save("phy", "one.phy", &phy_fixture::build());
    save("vvd", "v49.vvd", &mdl_common::geometry::vvd());
    save("vtx", "v49.vtx", &mdl_common::geometry::vtx());
    save("gltf_export", "sample.bin", &gltf_seed());
    save("render", "sample.bin", &gltf_seed());
    gltf::save_all();
    vtfs();
}

fn vtfs() {
    let dxt1 = vtf_support::dxt1_red_blue();
    save(
        "vtf",
        "dxt1.vtf",
        &vtf_support::vtf(5, 13, (4, 4), 1, &dxt1),
    );
    save(
        "vtf",
        "bgr888_mips.vtf",
        &vtf_support::vtf(1, 3, (2, 2), 2, &[9; 15]),
    );
}

/// `gltf_export` input: MDL and VVD lengths (u32 LE), then MDL, VVD, VTX.
fn gltf_seed() -> Vec<u8> {
    let (mdl, vvd) = (mdl_common::build(), mdl_common::geometry::vvd());
    let mut out = (mdl.len() as u32).to_le_bytes().to_vec();
    out.extend((vvd.len() as u32).to_le_bytes());
    out.extend(mdl.iter().chain(&vvd).chain(&mdl_common::geometry::vtx()));
    out
}
