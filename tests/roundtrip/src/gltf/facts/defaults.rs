use super::Fact;
use crate::gltf::read::{Clip, Glb, Scene};

/// With Blender's own defaults: names survive, extras and key times do
/// not.
pub fn defaults(sent: &Scene, back: &Scene, raw: &Glb) -> Vec<Fact> {
    let bare = raw.list("nodes").iter().all(|n| n["extras"].is_null());
    let names = |s: &Scene| -> Vec<String> { s.pieces.iter().map(|p| p.name.clone()).collect() };
    let same = names(sent) == names(back);
    let mut moving = back.clips.iter().filter(|c| c.keys > 2);
    let keys = |s: &Scene| s.clips.iter().map(|c| c.keys).sum::<usize>();
    let numbers = format!("{} -> {} keys", keys(sent), keys(back));
    let mut tracks = back.clips.iter().flat_map(|c| &c.tracks);
    let scaled = tracks.clone().any(|((_, path), _)| path == "scale") || back.clips.is_empty();
    let still = tracks.all(|(_, t)| !t.step || t.is_still());
    vec![
        ("defaults: node extras are dropped", bare, String::new()),
        ("defaults: mesh names survive", same, String::new()),
        ("defaults: keys are at 24 fps", moving.all(at_24), numbers),
        ("defaults: scale channels are added", scaled, String::new()),
        (
            "defaults: only still channels are STEP",
            still,
            String::new(),
        ),
    ]
}

/// One key per frame of a 24 fps scene.
fn at_24(c: &Clip) -> bool {
    let frames = (c.seconds * 24.0).round() as usize + 1;
    c.keys.abs_diff(frames) <= 1
}
