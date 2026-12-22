use super::file::{at, Glb};
use super::nodes::name;
use super::track::Track;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct Clip {
    pub name: String,
    /// Keys of the densest channel, and its length.
    pub keys: usize,
    pub seconds: f64,
    /// By `(node name, path)`.
    pub tracks: BTreeMap<(String, String), Track>,
}

impl Clip {
    pub fn read(glb: &Glb, anim: &Value) -> Option<Self> {
        let mut tracks = BTreeMap::new();
        for ch in anim["channels"].as_array()? {
            let node = glb.list("nodes").get(at(&ch["target"]["node"])?)?;
            let path = ch["target"]["path"].as_str()?.to_owned();
            let sampler = anim["samplers"].get(at(&ch["sampler"])?)?;
            let track = Track::read(glb, sampler, rest(node, &path))?;
            tracks.insert((name(node), path), track);
        }
        let ends = tracks.values().filter_map(|t| t.times.last().copied());
        Some(Self {
            name: name(anim),
            keys: tracks.values().map(|t| t.times.len()).max().unwrap_or(0),
            seconds: ends.fold(0.0, f64::max),
            tracks,
        })
    }
}

fn rest(node: &Value, path: &str) -> Vec<f64> {
    let or: &[f64] = match path {
        "rotation" => &[0.0, 0.0, 0.0, 1.0],
        "scale" => &[1.0; 3],
        _ => &[0.0; 3],
    };
    let at = |(i, or): (usize, &f64)| node[path][i].as_f64().unwrap_or(*or);
    or.iter().enumerate().map(at).collect()
}
