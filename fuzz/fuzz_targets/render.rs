#![no_main]

use libfuzzer_sys::fuzz_target;
use prybar_render::{
    film, measure, render, Angle, Film, Kind, Measure, NoTextures, Options, Take,
};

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
    let opts = Options {
        size: 64,
        views: vec![Angle::PosX, Angle::Top, Angle::Free],
        show: Kind::ALL.to_vec(),
        ruler: true,
        sequence,
        ..Options::default()
    };
    let _ = render(&ir, &opts, &mut NoTextures);
    let show = Film {
        cells: Some(3),
        trails: ir.bones.first().map(|b| b.name.clone()).into_iter().collect(),
        gif: ir.sequences.len() % 2 == 1,
        ..Film::default()
    };
    let take = Take { ir: &ir, sequence: 0, name: "a" };
    let _ = film(&[take], &show, &opts, &mut NoTextures);
    let ask = Measure {
        show: Kind::ALL.to_vec(),
        points: "a=1,2,3".parse().into_iter().collect(),
        probes: "+x:0,0".parse().into_iter().collect(),
        openings: "+x".parse().ok(),
        ..Measure::default()
    };
    let _ = measure(&ir, &ask);
});
