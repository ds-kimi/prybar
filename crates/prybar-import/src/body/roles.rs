use std::collections::HashMap;

use prybar_gltf::convention::{choice_name, parse_choice, Names, Record};

use super::Plain;
use crate::read::Gltf;

/// What a node's name says: body part, choice, LOD.
pub type Role = (String, String, usize);

pub struct Named<'a> {
    pub node: usize,
    /// Its name without the number Blender added.
    pub name: &'a str,
    pub role: Option<Role>,
}

/// Reads the names of `nodes`.
pub fn read<'a>(gltf: &'a Gltf, nodes: &[usize], record: Option<&Record>) -> Vec<Named<'a>> {
    let recorded = recorded(record);
    let names = gltf.nodes.iter().map(|n| n.name.as_str());
    let plain = Plain::new(names, recorded.keys().cloned().collect());
    let named = |&node: &usize| {
        let name = plain.name(&gltf.nodes[node].name);
        let role = recorded.get(name).cloned().or_else(|| parse(name));
        Named { node, name, role }
    };
    nodes.iter().map(named).collect()
}

/// The body group names in use: a plain mesh named like one must not join
/// its choices.
pub fn reserved(nodes: &[Named<'_>]) -> Names {
    let mut names = Names::default();
    for (part, ..) in nodes.iter().filter_map(|n| n.role.as_ref()) {
        names.reserve(part);
    }
    names
}

/// Every node name the export wrote. Looked up before parsing, as a
/// body part name may itself hold a slash.
fn recorded(record: Option<&Record>) -> HashMap<String, Role> {
    let mut out = HashMap::new();
    for part in record.iter().flat_map(|r| &r.body_parts) {
        for choice in &part.choices {
            for lod in 0..crate::MAX_LODS {
                let role = (part.name.clone(), choice.clone(), lod);
                out.insert(choice_name(&part.name, choice, lod), role);
            }
        }
    }
    out
}

fn parse(name: &str) -> Option<Role> {
    let found = parse_choice(name)?;
    Some((found.part.into(), found.choice.into(), found.lod))
}
