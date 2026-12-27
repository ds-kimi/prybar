mod counted;
mod materials;
mod posed;
mod skin;
mod sparse;
mod unbound;
mod variants;

use glam::Vec3;
use prybar_gltf::Units;
use prybar_import::{import, NoFiles, Options, Origin, Up};
use serde_json::json;

use crate::support::{read, File};

fn close(a: [f32; 3], b: [f32; 3]) {
    let ok = a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-3);
    assert!(ok, "{a:?} vs {b:?}");
}

/// Y up meters become Z up inches, on one static bone.
#[test]
fn plain_mesh_becomes_a_static_prop() {
    let back = read(&File::triangle()).unwrap();
    assert_eq!(back.origin, Origin::Foreign);
    let ir = &back.ir;
    assert_eq!(ir.name, "file.mdl");
    assert_eq!(
        (ir.bones.len(), ir.bones[0].name.as_str()),
        (1, "static_prop")
    );
    assert_eq!(ir.flags & 0x10, 0x10);
    let part = &ir.body_parts[0];
    assert_eq!(
        (part.name.as_str(), part.models[0].name.as_str()),
        ("cube", "cube")
    );
    let at: Vec<_> = part.models[0].vertices.iter().map(|v| v.position).collect();
    close(at[1], [39.37008, 0.0, 0.0]);
    close(at[2], [0.0, 0.0, 78.74016]);
    // Flat normal of a triangle facing +Z in glTF, which is -Y here.
    close(part.models[0].vertices[0].normal, [0.0, -1.0, 0.0]);
    assert_eq!(part.models[0].vertices[0].weights, [(0, 1.0)]);
}

#[test]
fn units_scale_and_up_axis_override() {
    let opts = Options {
        units: Some(Units::Source),
        scale: Some(3.0),
        up: Up::Z,
        name: Some("props/x.mdl".into()),
        ..Options::default()
    };
    let back = import(&File::triangle().glb(), &mut NoFiles, &opts).unwrap();
    let model = &back.ir.body_parts[0].models[0];
    close(model.vertices[2].position, [0.0, 6.0, 0.0]);
    assert_eq!(back.ir.name, "props/x.mdl");
    let bad = Options {
        scale: Some(f64::NAN),
        ..Options::default()
    };
    assert!(import(&File::triangle().glb(), &mut NoFiles, &bad).is_err());
}

/// A mirrored node turns its triangles inside out, so they are rewound;
/// the normal always agrees with the winding.
#[test]
fn mirrored_node_is_rewound() {
    for scale in [[1.0, 1.0, 1.0], [-1.0, 1.0, 1.0], [2.0, -1.0, -3.0]] {
        let mut file = File::triangle();
        file.json["nodes"][0]["scale"] = json!(scale);
        let normal = file.floats(&[0.0, 0.0, 1.0].repeat(3), "VEC3");
        file.json["meshes"][0]["primitives"][0]["attributes"]["NORMAL"] = normal.into();
        let back = read(&file).unwrap();
        let model = &back.ir.body_parts[0].models[0];
        let t = model.lods[0].meshes[0].triangles[0];
        let v = t.map(|i| Vec3::from_array(model.vertices[i as usize].position));
        let face = (v[1] - v[0]).cross(v[2] - v[0]);
        let normal = Vec3::from_array(model.vertices[0].normal);
        assert!(face.dot(normal) > 0.0, "{scale:?}");
    }
}
