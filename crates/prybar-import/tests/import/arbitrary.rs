// limits: allow fns -- three strategies only the two properties below use
//! Small documents whose every index, count and number may be wrong.

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{json, Value};

use super::support::{read, rig, File};
use prybar_import::{import, NoFiles, Options};

fn index() -> impl Strategy<Value = Value> {
    prop_oneof![3 => (0u64..4).prop_map(Value::from), 1 => Just(Value::Null)]
}

fn node() -> impl Strategy<Value = Value> {
    let number = prop_oneof![-2.0f64..2.0, Just(0.0), Just(1e300)];
    let names = ["body/a", "body/a/lod1", "body/a.001", "b/blank", "", "x"];
    let turn = prop::array::uniform4(number);
    let node = (
        index(),
        index(),
        vec(0u64..6, 0..3),
        turn,
        select(names.to_vec()),
    );
    node.prop_map(|(mesh, skin, children, r, name)| {
        json!({ "name": name, "mesh": mesh, "skin": skin, "children": children,
                "rotation": r, "translation": [r[0], r[1], r[2]] })
    })
}

/// Four accessors, two meshes sharing their primitives, some skins.
fn data() -> impl Strategy<Value = (Value, Value, Value)> {
    let kinds = select(vec!["SCALAR", "VEC2", "VEC3", "VEC4", "MAT4"]);
    let codes = select(vec![5121u32, 5123, 5125, 5126]);
    let accessor = (index(), 0u64..8, kinds, codes, 0u64..40, any::<bool>());
    let accessor = accessor.prop_map(|(view, count, kind, code, offset, normalized)| {
        json!({ "bufferView": view, "count": count, "type": kind, "componentType": code,
                "byteOffset": offset, "normalized": normalized })
    });
    let prim = (0u64..4, 0u64..4, index(), index(), 3u32..7);
    let prim = prim.prop_map(|(at, joints, indices, material, mode)| {
        json!({ "indices": indices, "material": material, "mode": mode, "attributes":
                { "POSITION": at, "NORMAL": at, "JOINTS_0": joints, "WEIGHTS_0": 3 } })
    });
    let skin = (vec(0u64..6, 0..4), index());
    let skin = skin.prop_map(|(j, m)| json!({ "joints": j, "inverseBindMatrices": m }));
    (vec(accessor, 4), vec(prim, 1..3), vec(skin, 0..3)).prop_map(|(a, p, s)| {
        let meshes = json!([{ "primitives": p }, { "primitives": p }]);
        (a.into(), meshes, s.into())
    })
}

proptest! {
    #[test]
    fn arbitrary_documents_never_panic(
        nodes in vec(node(), 1..6), data in data(), bin in vec(any::<u8>(), 256)
    ) {
        let json = json!({
            "asset": { "version": "2.0" }, "nodes": nodes,
            "accessors": data.0, "meshes": data.1, "skins": data.2,
            "buffers": [{}], "bufferViews": [
                { "buffer": 0, "byteLength": 256 },
                { "buffer": 0, "byteOffset": 64, "byteLength": 128 },
                { "buffer": 0, "byteLength": 256, "byteStride": 16 },
            ],
        });
        let Ok(back) = read(&File { json, bin }) else { return Ok(()) };
        for m in back.ir.body_parts.iter().flat_map(|p| &p.models) {
            let used = m.lods.iter().flat_map(|l| &l.meshes).flat_map(|m| &m.triangles);
            prop_assert!(used.flatten().all(|&i| (i as usize) < m.vertices.len()));
            let mut bones = m.vertices.iter().flat_map(|v| &v.weights);
            prop_assert!(bones.all(|w| usize::from(w.0) < back.ir.bones.len()));
        }
    }

    #[test]
    fn damaged_exports_never_panic(
        at in any::<prop::sample::Index>(), byte in any::<u8>(), cut in any::<bool>()
    ) {
        let file: File = prybar_gltf::export(&rig(), &prybar_gltf::Options::default()).into();
        let mut data = file.glb();
        let at = at.index(data.len());
        data[at] = byte;
        if cut {
            data.truncate(at);
        }
        let _ = import(&data, &mut NoFiles, &Options::default());
    }
}
