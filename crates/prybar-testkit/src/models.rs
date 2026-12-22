//! Small synthetic models for the writers, the glTF reader and the fuzz
//! seeds: no game assets, every feature by hand.

#[path = "../../prybar-mdl/tests/common/mod.rs"]
mod mdl;

mod living;
mod moving;
mod solid;

pub use living::living;
pub use moving::{animated, flexed};
pub use solid::{boxes, cube};

use prybar_mdl::ir::{BodyPart, Bone, Lod, LodMesh, Material, Mesh, ModelIr, SubModel, Vertex};

/// The parser tests' synthetic v49 model with its VVD and VTX loaded.
pub fn sample() -> ModelIr {
    let mut ir = prybar_mdl::parse(&mdl::build()).unwrap();
    let vvd = prybar_mdl::parse_vvd(&mdl::geometry::vvd()).unwrap();
    let vtx = prybar_mdl::parse_vtx(&mdl::geometry::vtx()).unwrap();
    prybar_mdl::load_geometry(&mut ir, &vvd, &vtx).unwrap();
    ir
}

/// Two bones (the second rotated and offset), one body part with a
/// two-LOD quad choice and a blank choice, two materials.
pub fn rig() -> ModelIr {
    let blank = SubModel {
        name: "blank".into(),
        ..SubModel::default()
    };
    let mat = |name: &str| Material {
        name: name.into(),
        flags: 0,
    };
    ModelIr {
        name: "test/rig.mdl".into(),
        bones: bones(),
        body_parts: vec![BodyPart {
            name: "body".into(),
            models: vec![quad(), blank],
            ..BodyPart::default()
        }],
        materials: vec![mat("skin"), mat("metal")],
        skins: vec![vec![0, 1]],
        ..ModelIr::default()
    }
}

/// `arm` sits 10 units up, turned 90 degrees about Z; `pose_to_bone`
/// is the exact inverse of that.
fn bones() -> Vec<Bone> {
    let h = std::f32::consts::FRAC_1_SQRT_2;
    let root = Bone {
        name: "root".into(),
        parent: -1,
        quat: [0.0, 0.0, 0.0, 1.0],
        pose_to_bone: [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ],
        ..Bone::default()
    };
    let arm = Bone {
        name: "arm".into(),
        parent: 0,
        position: [0.0, 0.0, 10.0],
        quat: [0.0, 0.0, h, h],
        pose_to_bone: [
            [0.0, 1.0, 0.0, 0.0],
            [-1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, -10.0],
        ],
        ..Bone::default()
    };
    vec![root, arm]
}

/// A 4x20 quad split across two materials; LOD 1 keeps one triangle.
fn quad() -> SubModel {
    let v = |x: f32, z: f32, bone: u8| Vertex {
        position: [x, 0.0, z],
        normal: [0.0, -1.0, 0.0],
        uv: [x / 4.0, z / 20.0],
        weights: vec![(bone, 1.0), (0, 0.0)],
    };
    let lod = |t: Vec<[u32; 3]>, u: Vec<[u32; 3]>| Lod {
        switch_point: 0.0,
        meshes: vec![LodMesh { triangles: t }, LodMesh { triangles: u }],
    };
    let mesh = |material| Mesh {
        material,
        ..Mesh::default()
    };
    let corners = [(0.0, 0.0, 0), (4.0, 0.0, 0), (0.0, 20.0, 1), (4.0, 20.0, 1)];
    SubModel {
        name: "a".into(),
        vertices: corners.iter().map(|&(x, z, b)| v(x, z, b)).collect(),
        meshes: vec![mesh(0), mesh(1)],
        lods: vec![
            lod(vec![[0, 1, 2]], vec![[1, 3, 2]]),
            lod(vec![[0, 1, 2]], vec![]),
        ],
        ..SubModel::default()
    }
}
