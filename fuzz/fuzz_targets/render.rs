#![no_main]

use libfuzzer_sys::fuzz_target;
use prybar_render::{render, NoTextures, Options};

// Input: two little-endian u32 lengths, then the MDL, VVD and VTX bytes
// back to back, as for the glTF target; small images keep runs fast.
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
    let sequence = (!ir.sequences.is_empty()).then_some(0);
    for grid in [1, 3] {
        let opts = Options { size: 32, grid, sequence, frame: 0.5, ..Options::default() };
        if let Ok(out) = render(&ir, &opts, &mut NoTextures) {
            let _ = out.image.png();
        }
    }
});
