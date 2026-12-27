use crate::qc::fmt::{num, quote, text_num};
use prybar_mdl::ir::{KvBlock, Physics};
use std::collections::HashMap;
use std::fmt::Write;

/// studiomdl writes a fifth of the friction it reads (measured: 1 becomes
/// 0.2, 0.2 becomes 0.04), so the stored one goes out five times as big.
const FRICTION: f32 = 5.0;

pub fn single(s: &mut String, phy: &Physics) {
    let Some(solid) = phy.blocks.iter().find(|b| b.name == "solid") else {
        return;
    };
    for (key, cmd) in [
        ("inertia", "$inertia"),
        ("damping", "$damping"),
        ("rotdamping", "$rotdamping"),
    ] {
        if let Some(v) = solid.get(key) {
            let _ = writeln!(s, "  {cmd} {}", text_num(v));
        }
    }
}

pub fn write(s: &mut String, phy: &Physics) {
    let names = solid_names(phy);
    for solid in phy.blocks.iter().filter(|b| b.name == "solid") {
        let Some(name) = solid.get("name") else {
            continue;
        };
        let pairs = [
            ("damping", "$jointdamping"),
            ("rotdamping", "$jointrotdamping"),
            ("inertia", "$jointinertia"),
            ("massbias", "$jointmassbias"),
        ];
        for (key, cmd) in pairs {
            if let Some(v) = solid.get(key) {
                let _ = writeln!(s, "  {cmd} {} {}", quote(name), text_num(v));
            }
        }
    }
    for c in phy.blocks.iter().filter(|b| b.name == "ragdollconstraint") {
        constraint(s, c, &names);
    }
}

fn constraint(s: &mut String, c: &KvBlock, names: &HashMap<&str, &str>) {
    let Some(child) = c.get("child").and_then(|i| names.get(i)) else {
        return;
    };
    for axis in ["x", "y", "z"] {
        let get = |k: &str| c.get(&format!("{axis}{k}")).unwrap_or("0");
        let friction: f32 = get("friction").trim().parse().unwrap_or(0.0);
        let _ = writeln!(
            s,
            "  $jointconstrain {} {axis} limit {} {} {}",
            quote(child),
            text_num(get("min")),
            text_num(get("max")),
            num(friction * FRICTION)
        );
    }
}

/// Bone name of each solid by its index, both as the text spells them.
pub fn solid_names(phy: &Physics) -> HashMap<&str, &str> {
    let solids = phy.blocks.iter().filter(|b| b.name == "solid");
    solids
        .filter_map(|b| Some((b.get("index")?, b.get("name")?)))
        .collect()
}
