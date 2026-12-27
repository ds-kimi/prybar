use super::contents;
use crate::facing;
use crate::qc::fmt::{num, quote, vec3};
use crate::qc::keyvalues;
use crate::qc::model_name;
use crate::qc::sanitize::{game_path, in_models};
use prybar_mdl::ModelIr;
use std::fmt::Write;

/// `STUDIOHDR_FLAGS_*` bits that come from a QC command; the rest are
/// computed by studiomdl and would be wrong to force.
const FLAG_COMMANDS: [(i32, &str); 9] = [
    (0x4, "$opaque"),
    (0x8, "$mostlyopaque"),
    (0x10, "$staticprop"),
    (0x200, "$obsolete"),
    (0x800, "$noforcedfade"),
    (0x1000, "$forcephonemecrossfade"),
    (0x10000, "$ambientboost"),
    (0x20000, "$donotcastshadows"),
    (0x40000, "$casttextureshadows"),
];

pub fn write(s: &mut String, ir: &ModelIr) {
    let _ = writeln!(s, "$modelname {}", quote(&model_name(&ir.name)));
    for dir in &ir.material_dirs {
        let _ = writeln!(s, "$cdmaterials {}", game_path(dir));
    }
    if !ir.surface_prop.is_empty() {
        let _ = writeln!(s, "$surfaceprop {}", quote(&ir.surface_prop));
    }
    contents::model(s, ir);
    flags(s, ir);
    let (illum, eye) = (
        facing::back(ir.illum_position),
        facing::back(ir.eye_position),
    );
    let _ = writeln!(s, "$illumposition {}", vec3(illum));
    let _ = writeln!(s, "$eyeposition {}", vec3(eye));
    boxes(s, ir);
    // Only MDL 2531 stores the speech crossfade window.
    if ir.phoneme_filter != [0.0; 2] {
        let [min, max] = ir.phoneme_filter;
        let _ = writeln!(s, "$phonemefilter {} {}", num(min), num(max));
    }
    for m in &ir.include_models {
        let _ = writeln!(s, "$includemodel {}", game_path(in_models(&m.path)));
    }
    if let Some(text) = keyvalues::body(&ir.key_values) {
        let _ = writeln!(s, "$keyvalues\n{{\n{text}\n}}");
    }
}

/// GoldSrc files (versions up to 14) have other flags under these bits.
fn flags(s: &mut String, ir: &ModelIr) {
    let set = |bit: i32| ir.version > 14 && ir.flags & bit != 0;
    for (_, cmd) in FLAG_COMMANDS.iter().filter(|(bit, _)| set(*bit)) {
        let _ = writeln!(s, "{cmd}");
    }
}

/// Zero boxes mean "let studiomdl compute it", so they are not written.
fn boxes(s: &mut String, ir: &ModelIr) {
    let pairs = [
        ("$bbox", ir.hull_min, ir.hull_max),
        ("$cbox", ir.view_min, ir.view_max),
    ];
    for (cmd, min, max) in pairs {
        if min != [0.0; 3] || max != [0.0; 3] {
            let _ = writeln!(s, "{cmd} {} {}", vec3(min), vec3(max));
        }
    }
}
