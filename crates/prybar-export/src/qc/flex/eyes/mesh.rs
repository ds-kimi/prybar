use prybar_mdl::ir::{Eyeball, Mesh, SubModel, Vec3};

/// How far from its centre the surface of an eye may be, in eye radii.
const REACH: f32 = 1.5;
/// Vertices looked at for the eyes of one model. Real faces take some ten
/// thousand; only a crafted file has eyes and meshes for more.
const MAX_LOOKS: usize = 1 << 24;

/// Whether the meshes of `model` can be searched for all of its eyes.
pub fn searchable(model: &SubModel) -> bool {
    let most = model.vertices.len();
    let looks = |m: &Mesh| usize::try_from(m.vertex_count).map_or(0, |n| n.min(most)) + 1;
    let all = model.meshes.iter().map(looks);
    let all = all.fold(0usize, usize::saturating_add);
    all.saturating_mul(model.eyeballs.len()) <= MAX_LOOKS
}

/// Skin slot of the mesh that is this eyeball: the one with the largest
/// part of its vertices on the ball around `origin` (model space); a few
/// strays are common. The texture index of the eyeball itself is 0 in every
/// model of HL2, CS:S and GMod; taken at its word, the face would be
/// compiled as an eye and the eyes as plain meshes.
pub fn slot(model: &SubModel, eye: &Eyeball, origin: Vec3) -> i32 {
    let mut best = (0.0, eye.texture);
    for mesh in &model.meshes {
        let share = share(model, mesh, origin, eye.radius * REACH);
        if share > best.0 {
            best = (share, mesh.material);
        }
    }
    best.1
}

/// The part of the vertices of `mesh` within `reach` of `origin`.
fn share(model: &SubModel, mesh: &Mesh, origin: Vec3, reach: f32) -> f32 {
    let at = |i: i32| usize::try_from(i).unwrap_or(0);
    let vertices = model.vertices.iter().skip(at(mesh.vertex_offset));
    let vertices = vertices.take(at(mesh.vertex_count));
    let near = vertices.filter(|v| {
        let d: f32 = (0..3).map(|c| (v.position[c] - origin[c]).powi(2)).sum();
        d < reach * reach
    });
    near.count() as f32 / mesh.vertex_count.max(1) as f32
}
