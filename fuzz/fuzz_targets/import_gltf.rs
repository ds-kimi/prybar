#![no_main]

use libfuzzer_sys::fuzz_target;
use prybar_import::{import, NoFiles, Options};

// Input: the bytes of a `.glb`, or a `.gltf` with embedded buffers.
fuzz_target!(|data: &[u8]| {
    let Ok(back) = import(data, &mut NoFiles, &Options::default()) else {
        return;
    };
    // What the writers index without asking must hold.
    for m in back.ir.body_parts.iter().flat_map(|p| &p.models) {
        let meshes = m.lods.iter().flat_map(|l| &l.meshes);
        let mut used = meshes.flat_map(|m| &m.triangles).flatten();
        assert!(used.all(|&i| (i as usize) < m.vertices.len()));
        let mut bones = m.vertices.iter().flat_map(|v| &v.weights);
        assert!(bones.all(|w| usize::from(w.0) < back.ir.bones.len()));
    }
});
