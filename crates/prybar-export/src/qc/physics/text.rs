use crate::qc::fmt::quote;
use crate::qc::sanitize::ident;
use prybar_mdl::ir::Physics;
use std::fmt::Write;

/// Blocks studiomdl writes itself, from other commands.
const OWN: [&str; 5] = [
    "solid",
    "ragdollconstraint",
    "collisionrules",
    "animatedfriction",
    "editparams",
];

/// `$collisiontext`: the blocks studiomdl copies as they are, such as the
/// `break` ones that name the gibs of a prop. Without it a rebuilt crate
/// breaks into nothing.
pub fn write(s: &mut String, phy: &Physics) {
    let blocks = phy.blocks.iter();
    let mut blocks = blocks
        .filter(|b| !OWN.contains(&b.name.as_str()))
        .peekable();
    if blocks.peek().is_none() {
        return;
    }
    s.push_str("\n$collisiontext\n{\n");
    for b in blocks {
        let _ = writeln!(s, "{} {{", ident(&b.name));
        for (key, value) in &b.pairs {
            let _ = writeln!(s, "  {} {}", quote(key), quote(value));
        }
        s.push_str("}\n");
    }
    s.push_str("}\n");
}
