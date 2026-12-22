use super::file::{at, Glb};
use super::nodes::name;
use serde_json::Value;

const EXT: &str = "KHR_materials_variants";

/// Names of the skins the file declares.
pub fn declared(glb: &Glb) -> Vec<String> {
    let list = glb.json["extensions"][EXT]["variants"].as_array();
    list.into_iter().flatten().map(name).collect()
}

/// `[own material, skin, material worn in it]` of one primitive. Skins
/// that change nothing are left out: whether they are listed is up to
/// the writer.
pub fn worn(glb: &Glb, prim: &Value) -> Vec<[String; 3]> {
    let names = declared(glb);
    let material = |v: &Value| at(v).and_then(|m| glb.list("materials").get(m)).map(name);
    let own = material(&prim["material"]).unwrap_or_default();
    let maps = prim["extensions"][EXT]["mappings"].as_array();
    let mut out = Vec::new();
    for map in maps.into_iter().flatten() {
        let worn = material(&map["material"]).unwrap_or_default();
        let skins = map["variants"].as_array().into_iter().flatten();
        for skin in skins.filter_map(|v| names.get(at(v)?)) {
            out.push([own.clone(), skin.clone(), worn.clone()]);
        }
    }
    out.retain(|[own, _, worn]| own != worn);
    out
}
