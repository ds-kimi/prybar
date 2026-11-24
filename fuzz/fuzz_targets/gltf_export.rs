#![no_main]

use libfuzzer_sys::fuzz_target;
use prybar_gltf::{export, Options};

// Input: two little-endian u32 lengths, then the MDL, VVD and VTX bytes
// back to back, so the fuzzer reaches the geometry joins too.
fuzz_target!(|data: &[u8]| {
    let Some((head, rest)) = data.split_at_checked(8) else {
        return;
    };
    let len =
        |i: usize| u32::from_le_bytes([head[i], head[i + 1], head[i + 2], head[i + 3]]) as usize;
    let Some((mdl, rest)) = rest.split_at_checked(len(0).min(rest.len())) else {
        return;
    };
    let (vvd, vtx) = rest.split_at(len(4).min(rest.len()));
    let Ok(mut ir) = prybar_mdl::parse(mdl) else {
        return;
    };
    if let (Ok(vvd), Ok(vtx)) = (prybar_mdl::parse_vvd(vvd), prybar_mdl::parse_vtx(vtx)) {
        let _ = prybar_mdl::load_geometry(&mut ir, &vvd, &vtx);
    }
    for lods in [false, true] {
        let _ = export(
            &ir,
            &Options {
                lods,
                ..Options::default()
            },
        )
        .glb();
    }
});
