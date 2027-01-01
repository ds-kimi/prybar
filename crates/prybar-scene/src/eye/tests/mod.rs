//! One flat eye, 2 units wide, seen from the front (-Y).

mod broken;
mod paint;
mod pictures;
mod place;

use prybar_mdl::ir::{
    BodyPart, Bone, Eyeball, Lod, LodMesh, Mesh, ModelIr, SubModel, Vec3, Vertex,
};

/// The eye is around (5, 0, 60). Its bone lies elsewhere.
fn eye(forward: Vec3, turned: f32) -> ModelIr {
    let mut bone = Bone::default();
    for (i, row) in bone.pose_to_bone.iter_mut().enumerate() {
        *row = [0.0; 4];
        row[i] = 1.0;
    }
    bone.pose_to_bone[2][3] = -50.0;
    let mut model = plate();
    model.eyeballs = vec![Eyeball {
        origin: [5.0, 0.0, 10.0],
        z_offset: turned,
        radius: 1.0,
        up: [0.0, 0.0, 1.0],
        forward,
        iris_scale: 1.0,
        ..Eyeball::default()
    }];
    ModelIr {
        bones: vec![bone],
        body_parts: vec![BodyPart {
            models: vec![model],
            ..BodyPart::default()
        }],
        ..ModelIr::default()
    }
}

/// The mesh, a unit in front of the eye. `u` grows to +X, as on Valve's
/// faces.
fn plate() -> SubModel {
    let corner = |(x, z): (f32, f32)| Vertex {
        position: [5.0 + x, -1.0, 60.0 + z],
        uv: [0.5 + x / 2.0, 0.5 - z / 2.0],
        ..Vertex::default()
    };
    let corners = [(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)];
    let triangles = vec![[0, 1, 2], [0, 2, 3]];
    SubModel {
        meshes: vec![Mesh::default()],
        vertices: corners.map(corner).to_vec(),
        lods: vec![Lod {
            meshes: vec![LodMesh { triangles }],
            ..Lod::default()
        }],
        ..SubModel::default()
    }
}
