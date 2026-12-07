//! What to do with the built folder, per mode.

use super::variant::renamed;
use super::Output;
use crate::skin::work::manifest::{Manifest, WorkTexture};
use std::path::Path;

/// Lines telling how to preview and ship the result, and in variant
/// mode the QC lines adding a skin family that uses the variants.
pub fn usage(
    man: &Manifest,
    done: &[(WorkTexture, Output)],
    out: &Path,
    suffix: Option<&str>,
) -> (Vec<String>, Option<String>) {
    let Some(s) = suffix else {
        return (replace_lines(&man.model, out), None);
    };
    let varied = |name: &str| {
        done.iter()
            .any(|(t, _)| t.uses.iter().any(|u| u.material == name))
    };
    let mut lines = Vec::new();
    for m in man.materials.iter().filter(|m| varied(&m.name)) {
        let path = renamed(&m.vmt, s);
        let path = path.strip_prefix("materials/").unwrap_or(&path);
        let path = path.strip_suffix(".vmt").unwrap_or(path);
        lines.push(format!(
            "Garry's Mod: ent:SetSubMaterial({}, \"{path}\")",
            m.index
        ));
    }
    lines.push(
        "Or add a skin family: decompile the model, put the qc lines in its $texturegroup, compile"
            .into(),
    );
    (lines, Some(qc(man, s, &varied)))
}

/// Every family as it is, then family 0 with the variant names.
fn qc(man: &Manifest, s: &str, varied: &dyn Fn(&str) -> bool) -> String {
    let row = |names: Vec<String>| {
        let quoted: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
        format!("\t{{ {} }}\n", quoted.join(" "))
    };
    let mut text = String::from("$texturegroup \"skinfamilies\"\n{\n");
    for f in &man.families {
        text += &row(f.materials.clone());
    }
    if let Some(first) = man.families.first() {
        let swap = |n: &String| {
            if varied(n) {
                format!("{n}_{s}")
            } else {
                n.clone()
            }
        };
        text += &row(first.materials.iter().map(swap).collect());
    }
    text + "}\n"
}

fn replace_lines(model: &str, out: &Path) -> Vec<String> {
    let o = out.display();
    vec![
        format!("Preview: prybar render \"{model}\" -o after.png --skin <n> --with \"{o}\""),
        format!(
            "Ship: mount \"{o}\" as an addon folder, or pack it (prybar pack \"{o}\" -o skin.vpk; \
             a .gma also needs an addon.json in the folder); the game loads these files instead \
             of the originals, no recompile"
        ),
    ]
}
