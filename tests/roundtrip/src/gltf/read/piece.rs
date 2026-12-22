use super::file::{at, Glb};
use super::nodes::name;
use super::vertex::{mark_sheets, vertices, Vertex};
use glam::{DMat4, DVec3};
use serde_json::Value;
use std::collections::{BTreeSet, HashMap, HashSet};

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
    /// Bind-pose bounds in inches.
    pub min: DVec3,
    pub max: DVec3,
}

impl Piece {
    /// `place` takes stored vertices to bind-pose world space.
    pub fn read(glb: &Glb, node: &Value, place: DMat4) -> Option<Self> {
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
            out.primitive(glb, prim, place)?;
            // Primitives may share one vertex accessor: count it once.
            let stored = at(&prim["attributes"]["POSITION"])?;
            if seen.insert(stored) {
                out.stored += at(&glb.list("accessors").get(stored)?["count"])?;
            }
        }
        Some(out)
    }

    fn primitive(&mut self, glb: &Glb, prim: &Value, place: DMat4) -> Option<()> {
        let (index, _) = glb.numbers(&prim["indices"])?;
        let index: Vec<usize> = index.into_iter().map(|i| i as usize).collect();
        let used: BTreeSet<usize> = index.iter().copied().collect();
        let mut placed = vertices(glb, prim, &used, place)?;
        let slot: HashMap<usize, usize> = used.iter().enumerate().map(|(n, &i)| (i, n)).collect();
        let packed = |t: &[usize; 3]| t.map(|i| slot[&i]);
        let triangles: Vec<_> = index.as_chunks().0.iter().map(packed).collect();
        mark_sheets(&mut placed, &triangles);
        for v in &placed {
            (self.min, self.max) = (self.min.min(v.at), self.max.max(v.at));
        }
        let corners = |t: &[usize; 3]| t.iter().copied().collect::<BTreeSet<_>>();
        let faces: HashSet<_> = triangles.iter().map(corners).collect();
        self.used.extend(placed);
        self.triangles += faces.iter().filter(|f| f.len() == 3).count();
        let material = at(&prim["material"]).and_then(|m| glb.list("materials").get(m));
        self.materials.extend(material.map(name));
        Some(())
    }
}
