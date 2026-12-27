use super::joints::solid_names;
use crate::qc::fmt::{quote, text_num};
use prybar_mdl::ir::Physics;
use std::fmt::Write;

/// The order `$animatedfriction` reads its values in.
const FRICTION: [&str; 5] = [
    "animfrictionmin",
    "animfrictionmax",
    "animfrictiontimein",
    "animfrictiontimehold",
    "animfrictiontimeout",
];

/// Past this many convex pieces studiomdl gives up on a concave model and
/// wraps it whole, unless `$maxconvexpieces` allows more.
const MAX_PIECES: usize = 40;

/// What holds for every solid: studiomdl repeats `$drag` in each.
pub fn whole(s: &mut String, phy: &Physics) {
    let mut solids = phy.blocks.iter().filter(|b| b.name == "solid");
    if let Some(drag) = solids.find_map(|b| b.get("drag")) {
        let _ = writeln!(s, "  $drag {}", text_num(drag));
    }
    let pieces = phy.solids.iter().map(|x| x.pieces.len()).max();
    if let Some(pieces) = pieces.filter(|&n| n > MAX_PIECES) {
        let _ = writeln!(s, "  $maxconvexpieces {pieces}");
    }
}

/// What a ragdoll says beside its solids and joints: which solids collide
/// with each other, merged joints and the friction of a dying animation.
pub fn write(s: &mut String, phy: &Physics) {
    let names = solid_names(phy);
    for pair in values(phy, "collisionrules", "collisionpair") {
        let ends = pair.split_once(',');
        let ends = ends.and_then(|(a, b)| names.get(a.trim()).zip(names.get(b.trim())));
        if let Some((a, b)) = ends {
            let _ = writeln!(s, "  $jointcollide {} {}", quote(a), quote(b));
        }
    }
    for pair in values(phy, "editparams", "jointmerge") {
        if let Some((parent, child)) = pair.split_once(',') {
            let _ = writeln!(s, "  $jointmerge {} {}", quote(parent), quote(child));
        }
    }
    if let Some(b) = phy.blocks.iter().find(|b| b.name == "animatedfriction") {
        let all = FRICTION.map(|k| text_num(b.get(k).unwrap_or("0")));
        let _ = writeln!(s, "  $animatedfriction {}", all.join(" "));
    }
}

/// Every value of `key`, which these blocks repeat.
fn values<'a>(phy: &'a Physics, block: &'a str, key: &'a str) -> impl Iterator<Item = &'a str> {
    let blocks = phy.blocks.iter().filter(move |b| b.name == block);
    let pairs = blocks.flat_map(|b| &b.pairs);
    pairs
        .filter(move |(k, _)| k == key)
        .map(|(_, v)| v.as_str())
}
