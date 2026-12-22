mod clip;
mod vertex;

use super::read::{Joint, Piece, Scene};
use glam::{DMat4, DQuat};

/// Inches a vertex or a mesh bound may move.
pub const MOVE: f64 = 1e-3;
/// Inches a bone may move. Blender rebuilds a bone's matrix from head,
/// tail and roll, and for some directions the result is not quite
/// orthonormal: the children of the vortigaunt's clavicle land 0.0115 off.
pub const BONE_MOVE: f64 = 0.02;
/// Radians a bone may turn, for the same reason (0.0024 on a finger of
/// the classic zombie).
pub const TURN: f64 = 4e-3;

/// Every way `back` differs from `sent`; empty means nothing was lost.
pub fn diff(sent: &Scene, back: &Scene) -> Vec<String> {
    let mut out = Vec::new();
    for ((what, a), (_, b)) in names(sent).into_iter().zip(names(back)) {
        if a != b {
            out.push(format!("{what}: {a:?} -> {b:?}"));
        }
    }
    // Past a missing name the lists no longer line up.
    if out.is_empty() {
        out.extend(sent.joints.iter().zip(&back.joints).filter_map(joint));
        out.extend(sent.pieces.iter().zip(&back.pieces).filter_map(piece));
        out.extend(sent.clips.iter().zip(&back.clips).filter_map(clip::clip));
    }
    out
}

fn names(s: &Scene) -> [(&'static str, Vec<&String>); 5] {
    [
        ("bones", s.joints.iter().map(|j| &j.name).collect()),
        ("meshes", s.pieces.iter().map(|p| &p.name).collect()),
        ("animations", s.clips.iter().map(|c| &c.name).collect()),
        ("materials", s.materials.iter().collect()),
        ("skins", s.variants.iter().collect()),
    ]
}

fn joint((a, b): (&Joint, &Joint)) -> Option<String> {
    let turned =
        |m: &DMat4| DQuat::from_mat4(&DMat4::from_quat(m.to_scale_rotation_translation().1));
    let moved = (a.bind.w_axis - b.bind.w_axis).length();
    let angle = turned(&a.bind).angle_between(turned(&b.bind));
    let ok = a.parent == b.parent && moved < BONE_MOVE && angle < TURN;
    (!ok).then(|| {
        format!(
            "bone {}: parent {} -> {}, moved {moved:.5}, turned {angle:.5}",
            a.name, a.parent, b.parent
        )
    })
}

/// Vertex counts may grow (see [`vertex::strays`]), so the vertices
/// themselves are matched instead.
fn piece((a, b): (&Piece, &Piece)) -> Option<String> {
    let moved = (a.min - b.min).length().max((a.max - b.max).length());
    let (lost, bent) = vertex::strays(&a.used, &b.used);
    let (new, bent_back) = vertex::strays(&b.used, &a.used);
    let (strays, bent) = (lost + new, bent.max(bent_back));
    // One corner is allowed on any mesh, or the smallest could never fold.
    let ok = strays == 0
        && bent <= 1 + (a.used.len() as f64 * vertex::BENT) as usize
        && a.triangles == b.triangles
        && a.shape_keys == b.shape_keys
        && a.materials == b.materials
        && a.skins == b.skins
        && moved < MOVE;
    let show = |p: &Piece| {
        let (v, t, k) = (p.used.len(), p.triangles, p.shape_keys.len());
        format!(
            "{v} vertices, {t} triangles, {k} shape keys, {:?}, {:?}",
            p.materials, p.skins
        )
    };
    (!ok).then(|| {
        format!(
            "mesh {}: {} -> {}, {strays} unmatched vertices, {bent} lost normals, bounds moved {moved:.5}",
            a.name,
            show(a),
            show(b)
        )
    })
}
