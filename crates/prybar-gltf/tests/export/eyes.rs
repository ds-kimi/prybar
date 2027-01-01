//! Eyes: the iris is painted into the base color, or a note says why not.

use prybar_gltf::{export_with, Iris, Options};
use prybar_mdl::ir::{Eyeball, ModelIr};

use crate::texture_map::{image, source};
use crate::{fixtures, validate};

/// The rig, its first material an eye with the iris at `path`.
fn eye(path: &str) -> (ModelIr, crate::texture_map::Map) {
    let mut ir = fixtures::rig();
    let model = &mut ir.body_parts[0].models[0];
    model.eyeballs = vec![Eyeball {
        texture: model.meshes[0].material,
        up: [0.0, 0.0, 1.0],
        forward: [0.0, -1.0, 0.0],
        iris_scale: 0.01,
        ..Eyeball::default()
    }];
    let mut src = source(None);
    let info = src.mats.get_mut(&0).unwrap();
    info.bump = None;
    info.iris = Some(Iris {
        path: path.into(),
        refract: true,
    });
    (ir, src)
}

#[test]
fn a_painted_eye_has_an_image_and_a_recorded_path_of_its_own() {
    let (ir, mut src) = eye("models/wood_normal");
    let doc = export_with(&ir, &Options::default(), &mut src);
    validate::glb(&doc, "eye");
    // Larger than the 4x4 it was made from.
    assert_eq!(image(&doc, 0).len(), 16 * 16 * 4);
    let ahead = |n: &&String| n.starts_with("Eyes look straight ahead");
    assert_eq!(doc.notes.iter().filter(ahead).count(), 1);
    let text = doc.json["nodes"].to_string();
    assert!(text.contains("models/wood_with_iris"), "{text}");
}

#[test]
fn an_eye_that_cannot_be_painted_keeps_its_base() {
    let (mut ir, mut src) = eye("models/gone");
    let gone = export_with(&ir, &Options::default(), &mut src);
    ir.body_parts[0].models[0].eyeballs.clear();
    let blind = export_with(&ir, &Options::default(), &mut src);
    let whys = [
        "texture materials/models/gone.vtf: not found",
        "no eyeball of the model has it",
    ];
    for (doc, why) in [gone, blind].iter().zip(whys) {
        validate::glb(doc, "blind");
        assert_eq!(image(doc, 0).len(), 4 * 4 * 4);
        let note = format!("Material skin: {why}; the eye is drawn without its iris");
        assert!(doc.notes.contains(&note), "{:?}", doc.notes);
        assert!(!doc.json["nodes"].to_string().contains("_with_iris"));
    }
}
