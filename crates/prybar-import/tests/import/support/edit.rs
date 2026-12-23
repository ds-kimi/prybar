// limits: allow fns -- one short edit per thing Blender changes
//! What Blender's importer and exporter do to our files, as measured on
//! real models (`scripts/roundtrip/roundtrip.sh --mode gltf`).

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::raw::{attributes, bytes, bytes_at};
use super::File;

/// Joints come back in another order, with their matrices.
pub fn reorder_joints(file: &mut File) {
    let skin = file.json["skins"][0].clone();
    let mut joints = skin["joints"].as_array().unwrap().clone();
    joints.reverse();
    let acc = skin["inverseBindMatrices"].as_u64().unwrap() as usize;
    let (bytes, _) = bytes(file, acc);
    let turned: Vec<u8> = bytes.rchunks(64).flatten().copied().collect();
    let ibm = file.accessor(&turned, (5126, joints.len(), "MAT4"));
    let last = joints.len() as u8 - 1;
    for acc in attributes(file, "JOINTS_0") {
        let at = bytes_at(file, acc);
        file.bin[at].iter_mut().for_each(|j| *j = last - *j);
    }
    file.json["skins"][0] = json!({ "joints": joints, "inverseBindMatrices": ibm });
}

/// Skinned meshes hang from the armature instead of the scene.
pub fn under_armature(file: &mut File) {
    let roots = file.json["scenes"][0]["nodes"].take();
    let mut roots = roots.as_array().unwrap().clone();
    let armature = roots.remove(0);
    let node = &mut file.json["nodes"][armature.as_u64().unwrap() as usize];
    node["children"].as_array_mut().unwrap().extend(roots);
    file.json["scenes"][0]["nodes"] = json!([armature]);
}

/// The exporter's default: no custom properties at all. It always keeps
/// the names of shape keys.
pub fn strip_extras(file: &mut File) {
    let lists = ["nodes", "meshes", "materials", "animations"];
    for list in lists {
        let list = file.json.get_mut(list).and_then(|l| l.as_array_mut());
        for item in list.into_iter().flatten() {
            let extras = item.as_object_mut().unwrap().remove("extras");
            if let Some(names) = extras.and_then(|mut e| e.get_mut("targetNames").map(Value::take))
            {
                item["extras"] = json!({ "targetNames": names });
            }
        }
    }
}

/// A new joint under the armature, at its origin.
pub fn add_joint(file: &mut File, name: &str) {
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({ "name": name }));
    let node = nodes.len() - 1;
    nodes[0]["children"]
        .as_array_mut()
        .unwrap()
        .push(node.into());
    let acc = file.json["skins"][0]["inverseBindMatrices"]
        .as_u64()
        .unwrap();
    let mut data = bytes(file, acc as usize).0;
    for i in 0..16 {
        let one = if i % 5 == 0 { 1f32 } else { 0.0 };
        data.extend(one.to_le_bytes());
    }
    let ibm = file.accessor(&data, (5126, data.len() / 64, "MAT4"));
    let skin = &mut file.json["skins"][0];
    skin["inverseBindMatrices"] = ibm.into();
    skin["joints"].as_array_mut().unwrap().push(node.into());
}

/// Every primitive gets its own vertices, only those it uses.
pub fn drop_unused(file: &mut File) {
    for m in 0..file.json["meshes"].as_array().unwrap().len() {
        for p in 0..file.json["meshes"][m]["primitives"]
            .as_array()
            .unwrap()
            .len()
        {
            let prim = file.json["meshes"][m]["primitives"][p].clone();
            let new = compact(file, &prim);
            let prim = &mut file.json["meshes"][m]["primitives"][p];
            (prim["indices"], prim["attributes"]) = new;
        }
    }
}

/// New indices and attributes holding only the vertices `prim` uses.
fn compact(file: &mut File, prim: &Value) -> (Value, Value) {
    let words = bytes(file, prim["indices"].as_u64().unwrap() as usize).0;
    let index = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap());
    let index: Vec<u32> = words.chunks(4).map(index).collect();
    let used: BTreeSet<u32> = index.iter().copied().collect();
    let place = |i: &u32| used.range(..i).count() as u32;
    let new: Vec<u8> = index.iter().flat_map(|i| place(i).to_le_bytes()).collect();
    let new = file.accessor(&new, (5125, index.len(), "SCALAR"));
    let mut attributes = json!({});
    for (name, acc) in prim["attributes"].as_object().unwrap() {
        let (data, spec) = bytes(file, acc.as_u64().unwrap() as usize);
        let size = data.len() / spec["count"].as_u64().unwrap() as usize;
        let row = |&i: &u32| data[i as usize * size..][..size].to_vec();
        let data: Vec<u8> = used.iter().flat_map(row).collect();
        let kind = spec["type"].as_str().unwrap();
        let component = spec["componentType"].as_u64().unwrap() as u32;
        attributes[name] = file.accessor(&data, (component, used.len(), kind)).into();
    }
    (new.into(), attributes)
}
