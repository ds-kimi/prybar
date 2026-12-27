//! Broken files give an error, never a panic.

mod arbitrary;
mod deep;
mod limits;
mod moving;

use prybar_import::{import, Error, Files, Options};
use serde_json::{json, Value};

use crate::support::{read, File};

fn refused(file: &File) -> String {
    match read(file) {
        Err(Error::Invalid(why)) => why,
        other => panic!("{other:?}"),
    }
}

#[test]
fn bad_indices_and_sizes_are_refused() {
    let edits: [(&str, Value); 9] = [
        ("/nodes/0/mesh", json!(7)),
        ("/nodes/0/skin", json!(-1)),
        ("/accessors/0/count", json!(4)),
        ("/accessors/0/count", json!(u64::MAX)),
        ("/accessors/0/bufferView", json!(9)),
        ("/accessors/0/componentType", json!(1)),
        ("/accessors/0/type", json!("VEC2")),
        ("/bufferViews/0/byteOffset", json!(u64::MAX)),
        ("/asset/version", json!("1.0")),
    ];
    for (at, value) in edits {
        let mut file = File::triangle();
        file.json["nodes"][0]["skin"] = Value::Null;
        *file.json.pointer_mut(at).unwrap() = value;
        assert!(!refused(&file).is_empty(), "{at}");
    }
    let mut file = File::triangle();
    let far = file.accessor(&[0, 1, 9], (5121, 3, "SCALAR"));
    file.json["meshes"][0]["primitives"][0]["indices"] = far.into();
    assert!(refused(&file).contains("\"cube\""));
    file.bin[0..4].copy_from_slice(&f32::NAN.to_le_bytes());
    file.json["meshes"][0]["primitives"][0]["indices"] = Value::Null;
    assert!(refused(&file).contains("broken number"));
    let mut cycle = File::triangle();
    cycle.json["nodes"][0]["children"] = json!([0]);
    assert!(read(&cycle).is_ok());
}

/// Only files next to the glTF are asked for, by their decoded name.
#[test]
fn outside_files_are_never_asked_for() {
    struct Log(Vec<String>);
    impl Files for Log {
        fn read(&mut self, path: &str) -> Result<Vec<u8>, String> {
            self.0.push(path.to_owned());
            Err("no".into())
        }
    }
    let mut log = Log(Vec::new());
    let uris = [
        "http://x/a.bin",
        "/etc/passwd",
        "C%3A/a.bin",
        "a%20b/%C3%A9.bin",
        "data:,x",
    ];
    for uri in uris {
        let mut file = File::triangle();
        file.json["buffers"][0]["uri"] = uri.into();
        let data = file.json.to_string();
        assert!(import(data.as_bytes(), &mut log, &Options::default()).is_err());
    }
    assert_eq!(log.0, ["a b/\u{e9}.bin"]);
    let mut packed = File::triangle();
    packed.json["extensionsRequired"] = json!(["KHR_draco_mesh_compression"]);
    assert!(refused(&packed).contains("compressed"));
}

/// A joint past what a model's numbers hold would be written as `inf`.
#[test]
fn a_joint_out_of_range_is_refused() {
    let bound = ([0; 4], [1.0, 0.0, 0.0, 0.0]);
    let mut file = File::skinned(["root", "tip"], &[bound]);
    file.json["skins"][0]["inverseBindMatrices"] = Value::Null;
    file.json["nodes"][2]["translation"] = json!([0.0, 1e39, 0.0]);
    assert!(refused(&file).contains("\"tip\""));
}
