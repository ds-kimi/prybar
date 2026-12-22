use super::file::{at, Glb};
use super::nodes::name;
use super::skins;
use super::vertex::{vertices, Skin, Vertex};
use glam::DVec3;
use serde_json::Value;
use std::collections::{BTreeSet, HashSet};

/// One mesh node: a body group choice at one LOD.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Piece {
    pub name: String,
    /// Vertices the triangles use, placed: Blender drops the others.
    pub used: Vec<Vertex>,
    pub stored: usize,
    /// Distinct triangles by corner set, as Blender keeps one face per
    /// set and none with a repeated corner.
    pub triangles: usize,
    pub shape_keys: Vec<String>,
    pub materials: BTreeSet<String>,
    /// `(material, skin, material worn in that skin)`.
    pub skins: BTreeSet<[String; 3]>,
    /// Bind-pose bounds in inches.
    pub min: DVec3,
    pub max: DVec3,
}

impl Piece {
    pub fn read(glb: &Glb, node: &Value, skin: Skin) -> Option<Self> {
        let mesh = glb.list("meshes").get(at(&node["mesh"])?)?;
        let names = mesh["extras"]["targetNames"].as_array();
        let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
        let mut out = Self {
            name: name(node),
            shape_keys: names.into_iter().flatten().map(text).collect(),
            min: DVec3::INFINITY,
            max: DVec3::NEG_INFINITY,
            ..Self::default()
        };
        let mut seen = HashSet::new();
        for prim in mesh["primitives"].as_array()? {
            out.primitive(glb, prim, skin)?;
            // Primitives may share one vertex accessor: count it once.
            let stored = at(&prim["attributes"]["POSITION"])?;
            if seen.insert(stored) {
                out.stored += at(&glb.list("accessors").get(stored)?["count"])?;
            }
        }
        Some(out)
    }

    fn primitive(&mut self, glb: &Glb, prim: &Value, skin: Skin) -> Option<()> {
        let (index, _) = glb.numbers(&prim["indices"])?;
        let index: Vec<usize> = index.into_iter().map(|i| i as usize).collect();
        // Blender drops a triangle with a repeated corner, and then the
        // vertices nothing else uses.
        let real = |t: &&[usize; 3]| t[0] != t[1] && t[1] != t[2] && t[2] != t[0];
        let index: Vec<_> = index.as_chunks::<3>().0.iter().filter(real).collect();
        let used: BTreeSet<usize> = index.iter().copied().flatten().copied().collect();
        let placed = vertices(glb, prim, &used, skin)?;
        for v in &placed {
            (self.min, self.max) = (self.min.min(v.at), self.max.max(v.at));
        }
        let corners = |t: &&[usize; 3]| BTreeSet::from(**t);
        let faces: HashSet<_> = index.iter().map(corners).collect();
        self.used.extend(placed);
        self.triangles += faces.len();
        let material = at(&prim["material"]).and_then(|m| glb.list("materials").get(m));
        self.materials.extend(material.map(name));
        self.skins.extend(skins::worn(glb, prim));
        Some(())
    }
}
