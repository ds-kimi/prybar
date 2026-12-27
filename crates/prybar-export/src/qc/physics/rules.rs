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
