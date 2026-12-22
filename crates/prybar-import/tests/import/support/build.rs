// limits: allow fns -- one impl
use prybar_gltf::Document;
use serde_json::{json, Value};

/// A glTF under construction or being edited.
#[derive(Clone)]
pub struct File {
    pub json: Value,
    pub bin: Vec<u8>,
}

impl From<Document> for File {
    fn from(d: Document) -> Self {
        File {
            json: d.json,
            bin: d.bin,
        }
    }
}

impl File {
    /// One triangle named `cube`, no normals, meters, Y up.
    pub fn triangle() -> Self {
        let json = json!({
            "asset": { "version": "2.0" },
            "scenes": [{ "nodes": [0] }],
            "nodes": [{ "name": "cube", "mesh": 0 }],
            "meshes": [{ "primitives": [{ "attributes": {} }] }],
            "buffers": [{}], "bufferViews": [], "accessors": [],
        });
        let bin = Vec::new();
        let mut file = File { json, bin };
        let at = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.0];
        let at = file.floats(&at, "VEC3");
        file.json["meshes"][0]["primitives"][0]["attributes"]["POSITION"] = at.into();
        file
    }

    /// Adds an accessor over `bytes` and gives its index.
    pub fn accessor(&mut self, bytes: &[u8], spec: (u32, usize, &str)) -> usize {
        self.bin.resize(self.bin.len().next_multiple_of(4), 0);
        let views = self.json["bufferViews"].as_array_mut().unwrap();
        views.push(json!({
            "buffer": 0, "byteOffset": self.bin.len(), "byteLength": bytes.len(),
        }));
        let view = views.len() - 1;
        self.bin.extend(bytes);
        self.json["buffers"][0]["byteLength"] = self.bin.len().into();
        let list = self.json["accessors"].as_array_mut().unwrap();
        list.push(json!({
            "bufferView": view, "componentType": spec.0, "count": spec.1, "type": spec.2,
        }));
        list.len() - 1
    }

    pub fn floats(&mut self, data: &[f32], kind: &str) -> usize {
        let width = match kind {
            "VEC2" => 2,
            "VEC3" => 3,
            "VEC4" => 4,
            "MAT4" => 16,
            _ => 1,
        };
        let bytes: Vec<u8> = data.iter().flat_map(|x| x.to_le_bytes()).collect();
        self.accessor(&bytes, (5126, data.len() / width, kind))
    }

    /// Two joints, `names`, one meter apart in Y, and the
    /// triangle's vertices all bound by the same `sets`.
    pub fn skinned(names: [&str; 2], sets: &[([u8; 4], [f32; 4])]) -> Self {
        let mut file = File::triangle();
        file.json["nodes"] = json!([
            { "name": "cube", "mesh": 0, "skin": 0 },
            { "name": names[0], "children": [2] },
            { "name": names[1], "translation": [0.0, 1.0, 0.0] },
        ]);
        file.json["scenes"][0]["nodes"] = json!([0, 1]);
        let mut ibm = [0f32; 32];
        (0..8).for_each(|i| ibm[i / 4 * 16 + i % 4 * 5] = 1.0);
        ibm[16 + 13] = -1.0;
        let ibm = file.floats(&ibm, "MAT4");
        file.json["skins"] = json!([{ "joints": [1, 2], "inverseBindMatrices": ibm }]);
        for (n, (joints, weights)) in sets.iter().enumerate() {
            let joints = file.accessor(&joints.repeat(3), (5121, 3, "VEC4"));
            let weights = file.floats(&weights.repeat(3), "VEC4");
            let to = &mut file.json["meshes"][0]["primitives"][0]["attributes"];
            to[format!("JOINTS_{n}")] = joints.into();
            to[format!("WEIGHTS_{n}")] = weights.into();
        }
        file
    }

    pub fn glb(&self) -> Vec<u8> {
        let (json, bin) = (self.json.clone(), self.bin.clone());
        let notes = Vec::new();
        Document { json, bin, notes }.glb().unwrap()
    }
}
