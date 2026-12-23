#![no_main]

use std::sync::{Arc, LazyLock};

use libfuzzer_sys::fuzz_target;
use prybar_export::qc::{decompile_files, QcOptions};
use prybar_import::{import, Import, NoFiles, Options};
use prybar_testkit::models::living;

static LIKE: LazyLock<Options> = LazyLock::new(|| Options {
    like: Some(Arc::new(living())),
    ..Options::default()
});

// Input: the bytes of a `.glb`, or a `.gltf` with embedded buffers. Read
// on its own, then over a model with some of everything.
fuzz_target!(|data: &[u8]| {
    for opts in [&Options::default(), &LIKE] {
        let Ok(back) = import(data, &mut NoFiles, opts) else {
            return;
        };
        holds(&back);
        decompile_files(&back.ir, QcOptions { split: false });
    }
});

/// What the writers index without asking.
fn holds(back: &Import) {
    let ir = &back.ir;
    for m in ir.body_parts.iter().flat_map(|p| &p.models) {
        let meshes = m.lods.iter().flat_map(|l| &l.meshes);
        let mut used = meshes.flat_map(|m| &m.triangles).flatten();
        assert!(used.all(|&i| (i as usize) < m.vertices.len()));
        let mut bones = m.vertices.iter().flat_map(|v| &v.weights);
        assert!(bones.all(|w| usize::from(w.0) < ir.bones.len()));
        for mesh in &m.meshes {
            let mut moved = mesh.flexes.iter().flat_map(|f| &f.deltas);
            assert!(moved.all(|d| i32::from(d.index) < mesh.vertex_count));
        }
    }
    let mut frames = ir.animations.iter().flat_map(|a| &a.frames);
    assert!(frames.all(|f| f.len() == ir.bones.len()));
    let mut anims = ir.sequences.iter().flat_map(|s| &s.anims);
    assert!(anims.all(|&a| (a as usize) < ir.animations.len()));
}
