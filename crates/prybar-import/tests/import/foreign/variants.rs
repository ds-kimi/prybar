// limits: allow fns -- the builder and reader only these tests use
use prybar_import::Import;
use serde_json::{json, Value};

use crate::support::{read, File};

/// Two triangles in materials 0 and 1, and `variants` that put other
/// ones on them: `maps[prim]` lists `[material, variant]`.
fn worn(variants: &[&str], own: [usize; 2], maps: [&[[usize; 2]]; 2]) -> Import {
    let mut file = File::triangle();
    let prim = file.json["meshes"][0]["primitives"][0].clone();
    let map = |[m, v]: &[usize; 2]| json!({ "material": m, "variants": [v] });
    let prims = own.iter().zip(maps).map(|(own, maps)| {
        let mut prim = prim.clone();
        prim["material"] = json!(own);
        let maps: Vec<Value> = maps.iter().map(map).collect();
        prim["extensions"] = json!({ "KHR_materials_variants": { "mappings": maps } });
        prim
    });
    file.json["meshes"][0]["primitives"] = prims.collect();
    let named = |n: &&str| json!({ "name": n });
    file.json["materials"] = ["a", "b", "c", "d"].iter().map(named).collect();
    let variants: Vec<Value> = variants.iter().map(named).collect();
    file.json["extensions"] = json!({ "KHR_materials_variants": { "variants": variants } });
    read(&file).unwrap()
}

fn families(import: &Import) -> Vec<String> {
    let ir = &import.ir;
    let name = |&m: &u16| ir.materials[usize::from(m)].name.as_str();
    let row = |r: &Vec<u16>| r.iter().map(name).collect::<Vec<_>>().join(" ");
    ir.skins.iter().map(row).collect()
}

/// The first variant is what the file shows, or our export wrote them:
/// they are the skins. If not, what the file shows comes first.
#[test]
fn skin_0_is_what_the_author_sees() {
    let maps: [&[[usize; 2]]; 2] = [&[[0, 0], [2, 1]], &[]];
    let same = worn(&["red", "gold"], [0, 1], maps);
    assert_eq!(families(&same), ["a b", "c b"]);
    assert_eq!(same.report.skins, ["red", "gold"]);
    assert_eq!(same.report.warnings, [""; 0]);
    let ours = worn(&["skin0", "skin1"], [2, 1], maps);
    assert_eq!(
        families(&ours),
        ["a b", "c b"],
        "saved while showing skin 1"
    );
    let other = worn(&["red", "gold"], [3, 1], maps);
    assert_eq!(families(&other), ["d b", "a b", "c b"]);
    assert_eq!(other.report.skins[0], "shown in the file");
    assert_eq!(other.report.warnings.len(), 1);
}

/// Source tells slots apart by their material in skin 0 only.
#[test]
fn a_material_that_changes_two_ways_is_copied() {
    let maps: [&[[usize; 2]]; 2] = [&[[0, 0], [1, 1]], &[[0, 0], [2, 1]]];
    let back = worn(&["x", "y"], [0, 0], maps);
    assert_eq!(families(&back), ["a a_skin_copy", "b c"]);
    assert_eq!(back.report.fixes.len(), 1);
    assert_eq!(back.materials[1].copy_of.as_deref(), Some("a"));
}

/// Blender keeps the variants when a mesh gets another material.
#[test]
fn a_new_material_in_a_skinned_export_is_used() {
    let maps: [&[[usize; 2]]; 2] = [&[[0, 0], [2, 1]], &[]];
    let back = worn(&["skin0", "skin1"], [3, 1], maps);
    assert_eq!(families(&back), ["d b", "c b"]);
    assert_eq!(back.report.warnings.len(), 1);
    // One that another skin has cannot be told from showing that skin.
    let maps: [&[[usize; 2]]; 2] = [&[[0, 0], [2, 1]], &[[1, 0], [3, 1]]];
    let back = worn(&["skin0", "skin1"], [2, 1], maps);
    assert_eq!(families(&back), ["a b", "c d"]);
    assert!(back.report.warnings[0].contains("do not all show the same skin"));
}

/// An index past the lists is a missing material, not a crash.
#[test]
fn wrong_indices_are_survived() {
    let maps: [&[[usize; 2]]; 2] = [&[[99, 0], [1, 77]], &[[0, 1]]];
    let back = worn(&["x", "y"], [0, 50], maps);
    assert_eq!(back.ir.skins.len(), 3);
    assert_eq!(back.ir.materials.len(), back.materials.len());
}

/// Skins that need more materials than a model may have are left out.
#[test]
fn skins_past_the_material_limit_are_dropped() {
    let names: Vec<String> = (0..40).map(|i| format!("m{i}")).collect();
    let mut file = File::triangle();
    let named = |n: &String| json!({ "name": n });
    file.json["materials"] = names.iter().map(named).collect();
    let variants: Vec<Value> = names.iter().map(named).collect();
    file.json["extensions"] = json!({ "KHR_materials_variants": { "variants": variants } });
    let maps: Vec<Value> = (0..40)
        .map(|i| json!({ "material": i, "variants": [i] }))
        .collect();
    let prim = &mut file.json["meshes"][0]["primitives"][0];
    prim["material"] = json!(0);
    prim["extensions"] = json!({ "KHR_materials_variants": { "mappings": maps } });
    let back = read(&file).unwrap();
    assert_eq!((back.ir.materials.len(), back.ir.skins.len()), (32, 32));
    assert_eq!(back.report.skins.len(), 32);
    assert!(back.report.warnings[0].contains("first 32 of 40 skins"));
}

/// The copies a skin needs go away with it: without skins this is one
/// material.
#[test]
fn a_skin_that_needs_too_many_copies_is_dropped() {
    let mut file = File::triangle();
    let prim = file.json["meshes"][0]["primitives"][0].clone();
    let prims = (1..41).map(|i| {
        let mut prim = prim.clone();
        prim["material"] = json!(0);
        let maps = json!([{ "material": i, "variants": [1] }]);
        prim["extensions"] = json!({ "KHR_materials_variants": { "mappings": maps } });
        prim
    });
    file.json["meshes"][0]["primitives"] = prims.collect();
    let named = |i: usize| json!({ "name": format!("m{i}") });
    file.json["materials"] = (0..41).map(named).collect();
    let variants = json!([{ "name": "plain" }, { "name": "party" }]);
    file.json["extensions"] = json!({ "KHR_materials_variants": { "variants": variants } });
    let back = read(&file).unwrap();
    assert_eq!(families(&back), ["m0"]);
    let meshes = &back.ir.body_parts[0].models[0].meshes;
    assert!(meshes.iter().all(|m| m.material == 0));
}

/// A mesh the scene does not show has no say in what skin 0 is.
#[test]
fn unused_meshes_do_not_move_the_skins() {
    let mut file = File::triangle();
    let mut mesh = file.json["meshes"][0].clone();
    file.json["materials"] = json!([{ "name": "a" }, { "name": "b" }]);
    let maps = json!([{ "material": 0, "variants": [0] }, { "material": 1, "variants": [1] }]);
    let maps = json!({ "KHR_materials_variants": { "mappings": maps } });
    let variants = json!([{ "name": "red" }, { "name": "gold" }]);
    file.json["extensions"] = json!({ "KHR_materials_variants": { "variants": variants } });
    for (mesh, material) in [(&mut file.json["meshes"][0], 0), (&mut mesh, 1)] {
        mesh["primitives"][0]["material"] = json!(material);
        mesh["primitives"][0]["extensions"] = maps.clone();
    }
    file.json["meshes"].as_array_mut().unwrap().push(mesh);
    assert_eq!(families(&read(&file).unwrap()), ["a", "b"]);
}
