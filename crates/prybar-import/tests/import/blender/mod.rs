//! Our export changed the way Blender changes it.

mod edits;
mod joints;

use prybar_gltf::{export, Options, Units};
use prybar_import::Origin;
use serde_json::json;

use crate::support::*;

/// Every change at once; `extras` keeps the custom properties.
pub fn through_blender(units: Units, extras: bool) -> File {
    let opts = Options {
        lods: true,
        units,
        ..Options::default()
    };
    let mut file: File = export(&rig(), &opts).into();
    under_armature(&mut file);
    drop_unused(&mut file);
    reorder_joints(&mut file);
    // Blender writes objects in its own order, parts and choices mixed.
    let armature = &mut file.json["nodes"][0]["children"];
    armature.as_array_mut().unwrap().reverse();
    file.json["asset"]["generator"] = json!("Khronos glTF Blender I/O v5.3.43");
    if !extras {
        strip_extras(&mut file);
    }
    file
}

#[test]
fn extras_kept_restores_everything() {
    let back = read(&through_blender(Units::Meters, true)).unwrap();
    same(&rig(), &back.ir);
    assert_eq!(back.origin, Origin::Recorded);
    assert_eq!(back.report.warnings, [""; 0]);
}

/// Order is gone with the record, so parts and bones are found by name.
#[test]
fn extras_lost_still_gives_the_same_shape() {
    for units in [Units::Meters, Units::Source] {
        let back = read(&through_blender(units, false)).unwrap();
        assert_eq!(back.origin, Origin::Named);
        assert_eq!(back.report.warnings.len(), 1, "{:?}", back.report.warnings);
        assert!(back.report.warnings[0].contains("Custom Properties"));
        let (mut want, mut got) = (rig(), back.ir);
        assert_eq!(got.bones[0].name, "root");
        for ir in [&mut want, &mut got] {
            ir.bones[1..].sort_by(|a, b| a.name.cmp(&b.name));
            ir.body_parts.sort_by(|a, b| a.name.cmp(&b.name));
        }
        same_bones(&want, &got);
        for (a, b) in want.body_parts.iter().zip(&got.body_parts) {
            assert_eq!((&a.name, a.models.len()), (&b.name, b.models.len()));
        }
        let models = &got.body_parts[0].models;
        let quad = models.iter().find(|m| m.name == "a").unwrap();
        assert_eq!(quad.lods.len(), 2);
        assert_eq!(quad.lods[1].switch_point, 10.0, "default distance");
    }
}

/// Blender numbers a copied object; the number goes only when the plain
/// name is free.
#[test]
fn numbered_names_are_read_plain() {
    let mut file = through_blender(Units::Meters, false);
    for node in file.json["nodes"].as_array_mut().unwrap() {
        if node["name"] == "body/a" {
            node["name"] = json!("body/a.001");
        }
    }
    let back = read(&file).unwrap();
    let body = back
        .ir
        .body_parts
        .iter()
        .find(|p| p.name == "body")
        .unwrap();
    let mut names: Vec<_> = body.models.iter().map(|m| &m.name).collect();
    names.sort();
    assert_eq!(names, ["a", "blank"]);
}
