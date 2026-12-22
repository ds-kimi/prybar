use prybar_import::{import, Files, Options};
use serde_json::json;

use crate::support::{read, File};

/// Sparse values replace the dense ones, or stand on zeros.
#[test]
fn sparse_accessors_are_read() {
    let mut file = File::triangle();
    let at = file.accessor(&[0, 2], (5121, 2, "SCALAR"));
    let to = file.floats(&[0.0, 0.0, 9.0, 0.0, 5.0, 0.0], "VEC3");
    let view = |i: usize| file.json["accessors"][i]["bufferView"].clone();
    let sparse = json!({ "count": 2, "indices": { "bufferView": view(at), "componentType": 5121 },
                         "values": { "bufferView": view(to) } });
    file.json["accessors"][0]["sparse"] = sparse;
    let meters = |file: &File| {
        let ir = read(file).unwrap().ir;
        let vertices = &ir.body_parts[0].models[0].vertices;
        let round = |x: f32| (x * 0.0254).round() as i32;
        vertices
            .iter()
            .map(|v| v.position.map(round))
            .collect::<Vec<_>>()
    };
    assert_eq!(meters(&file), [[0, -9, 0], [1, 0, 0], [0, 0, 5]]);
    file.json["accessors"][0]
        .as_object_mut()
        .unwrap()
        .remove("bufferView");
    assert_eq!(meters(&file), [[0, -9, 0], [0, 0, 0], [0, 0, 5]]);
}

/// Many buffers may name one file; it is read once.
#[test]
fn a_buffer_file_is_read_once() {
    struct Count(usize, Vec<u8>);
    impl Files for Count {
        fn read(&mut self, _: &str) -> Result<Vec<u8>, String> {
            self.0 += 1;
            Ok(self.1.clone())
        }
    }
    let mut file = File::triangle();
    file.json["buffers"] = vec![json!({ "uri": "mesh.bin" }); 50].into();
    let mut files = Count(0, file.bin.clone());
    let data = file.json.to_string();
    import(data.as_bytes(), &mut files, &Options::default()).unwrap();
    assert_eq!(files.0, 1);
}

/// A mesh called blank is a mesh, unless it is a body group choice.
#[test]
fn blank_meshes() {
    let mut file = File::triangle();
    file.json["nodes"][0]["name"] = json!("Blank");
    assert_eq!(
        read(&file).unwrap().ir.body_parts[0].models[0]
            .vertices
            .len(),
        3
    );
    let nodes = file.json["nodes"].as_array_mut().unwrap();
    nodes.push(json!({ "name": "hat/blank", "mesh": 0 }));
    file.json["scenes"][0]["nodes"] = json!([0, 1]);
    let back = read(&file).unwrap();
    assert!(back.ir.body_parts[1].models[0].lods.is_empty());
    assert!(back.report.warnings[0].contains("left out"));
}
