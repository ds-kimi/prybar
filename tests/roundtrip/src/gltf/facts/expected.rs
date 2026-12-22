use super::Fact;
use crate::gltf::read::{name, roots, Glb, Piece, Scene};

/// With the settings prybar asks for. `raw` is the returned file.
pub fn expected(sent: &Scene, back: &Scene, raw: &Glb) -> Vec<Fact> {
    let generator = raw.json["asset"]["generator"].as_str().unwrap_or("none");
    let blender = generator.starts_with("Khronos glTF Blender I/O");
    let skinned = |i: usize| !raw.list("nodes")[i]["skin"].is_null();
    let nested = !roots(raw).into_iter().any(skinned);
    let kept_order = sent.joint_order == back.joint_order;
    let off = scale_drift(back);
    let mut images = raw.list("images").iter().map(name);
    let renamed = images.all(|n| n.starts_with("Image_"));
    vec![
        ("generator is Blender's", blender, generator.into()),
        ("skinned meshes are not scene roots", nested, String::new()),
        ("joint order is kept or not", true, kept_order.to_string()),
        ("scale stays at 1", off < 1e-3, format!("off by {off:.1e}")),
        vertices(sent, back),
        ("compared", true, compared(sent)),
        ("images are renamed Image_N", renamed, String::new()),
    ]
}

fn vertices(sent: &Scene, back: &Scene) -> Fact {
    let sum = |s: &Scene, f: fn(&Piece) -> usize| s.pieces.iter().map(f).sum::<usize>();
    let (stored, used) = (sum(sent, |p| p.stored), sum(sent, |p| p.used.len()));
    let left = sum(back, |p| p.stored);
    let numbers = format!("{stored} stored, {used} used -> {left}");
    // 16-bit custom normals split a few (6% on combine_scanner); far more
    // would be a new behavior.
    let ok = left >= used && left <= used + (used / 10).max(4);
    ("unused vertices are dropped, few are split", ok, numbers)
}

/// How much of the model the vertex and skin checks had to work with: a
/// pass over zero weights says nothing.
fn compared(s: &Scene) -> String {
    let vertices = || s.pieces.iter().flat_map(|p| &p.used);
    let weights: usize = vertices().map(|v| v.bones.len()).sum();
    let moves: usize = vertices().map(|v| v.shapes.len()).sum();
    let swaps: usize = s.pieces.iter().map(|p| p.skins.len()).sum();
    format!("{weights} weights, {moves} shape key moves, {swaps} skin swaps")
}

/// How far any scale key is from 1.
fn scale_drift(s: &Scene) -> f64 {
    let tracks = s.clips.iter().flat_map(|c| &c.tracks);
    let scale = tracks.filter(|((_, path), _)| path == "scale");
    let off = scale.flat_map(|(_, t)| &t.values).map(|v| (v - 1.0).abs());
    // Not `max`: it would drop a NaN key.
    off.fold(0.0, |worst, v| if v <= worst { worst } else { v })
}
