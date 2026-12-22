use std::collections::{HashMap, HashSet};

use prybar_gltf::convention::{choice_name, parse_choice, Record};

use super::place::Parts;
use super::plain::{plain, taken};
use super::{order, Names, Part};
use crate::read::Gltf;
use crate::tree::Tree;

/// What a node's name says: body part, choice, LOD.
type Role = (String, String, usize);

/// The body parts of the shown scene. `<part>/<choice>[/lodN]` nodes
/// group into choices; any other mesh is a body part of its own.
/// `joints` tells which nodes are bones.
pub fn collect(
    gltf: &Gltf,
    tree: &Tree,
    record: Option<&Record>,
    joints: &HashMap<usize, u8>,
) -> Vec<Part> {
    let recorded = recorded(record);
    let whole: HashSet<String> = recorded.keys().cloned().collect();
    let (taken, mut names) = (taken(gltf), Names::default());
    let mut parts = Parts::default();
    for &i in &tree.order[..tree.shown] {
        let node = &gltf.nodes[i];
        let name = plain(&node.name, &taken, &whole);
        let known = recorded.get(name).cloned().or_else(|| parse(name));
        let Some((part, choice, lod)) = role(gltf, (i, name, known), joints, &mut names) else {
            continue;
        };
        let choice = parts.choice(part, choice);
        choice.at = choice.at.or(node.extras["choice"].as_u64());
        // A mesh named blank stands for an empty choice.
        let mesh = node.mesh.is_some() && !choice.name.eq_ignore_ascii_case("blank");
        if mesh || lod > 0 {
            let level = choice.levels.entry(lod).or_default();
            level.extend(mesh.then_some(i));
        }
    }
    let mut parts = parts.list;
    order::restore(&mut parts, record);
    parts
}

/// What node `i` adds to the model, if anything. `known` is what its
/// name says.
fn role(
    gltf: &Gltf,
    (i, name, known): (usize, &str, Option<Role>),
    joints: &HashMap<usize, u8>,
    names: &mut Names,
) -> Option<Role> {
    let node = &gltf.nodes[i];
    let Some(mesh) = node.mesh else {
        // An empty is a blank choice only when it is named like one and
        // does not just group other objects.
        let blank = node.children.is_empty() && !joints.contains_key(&i);
        return known.filter(|_| blank);
    };
    known.or_else(|| {
        let mesh = gltf.meshes.get(mesh).map_or("", |m| &m.name);
        let own = names.unique(if name.is_empty() { mesh } else { name }, "mesh");
        Some((own.clone(), own, 0))
    })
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
