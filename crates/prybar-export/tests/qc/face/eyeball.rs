use prybar_export::qc::{qc_files, Names, QcOptions};
use prybar_mdl::ir::{Mesh, Vertex};

/// Every real model has texture 0 on its eyeballs; the eye is the
/// mesh around the centre of the eyeball.
#[test]
fn an_eyeball_names_the_mesh_around_it() {
    let mut ir = crate::fixture::ir();
    let face = &mut ir.body_parts[0].models[0];
    face.eyeballs[0].texture = 0;
    let o = face.eyeballs[0].origin;
    let bone = &ir.bones[1].pose_to_bone;
    let eye = [o[0] - bone[0][3], o[1], o[2]];
    let at = |x: f32| Vertex {
        position: [eye[0] + x, eye[1], eye[2]],
        ..Vertex::default()
    };
    // Skin that touches the eye and goes on, then the eye with a stray.
    face.vertices = [0.4, 30.0, 31.0, 0.5, -0.5, 6.0].map(at).to_vec();
    let mesh = |material, vertex_offset| Mesh {
        material,
        vertex_offset,
        vertex_count: 3,
        flexes: face.meshes[0].flexes.clone(),
        ..Mesh::default()
    };
    face.meshes = vec![mesh(0, 0), mesh(1, 3)];
    let text = &qc_files(&ir, &Names::new(&ir), QcOptions::default())[0].text;
    let line = text.lines().find(|l| l.contains("  eyeball ")).unwrap();
    assert!(line.contains("\"eyeball_r\""), "{line}");
}
