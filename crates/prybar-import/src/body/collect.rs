use std::collections::HashMap;

use prybar_gltf::convention::{Names, Record};

use super::place::Parts;
use super::roles::{self, Named, Role};
use super::{order, Part};
use crate::read::Gltf;
use crate::report::ImportReport;
use crate::tree::Tree;
use crate::{attach, physics};

const BLANK: &str = "stands for an empty choice: its mesh was left out. Rename it to keep it";

/// Far past the limit: the import fails either way, and each part of a
/// hostile file costs memory.
const ENOUGH: usize = 1024;

/// The body parts of the shown scene. `<part>/<choice>[/lodN]` nodes
/// group into choices; any other mesh is a body part of its own.
/// `joints` tells which nodes are bones.
pub fn collect(
    gltf: &Gltf,
    tree: &Tree,
    record: Option<&Record>,
    joints: &HashMap<usize, u8>,
    report: &mut ImportReport,
) -> Vec<Part> {
    let nodes = roles::read(gltf, &tree.order[..tree.shown], record);
    let (mut names, mut parts) = (roles::reserved(&nodes), Parts::default());
    for item in nodes {
        if parts.list.len() > ENOUGH {
            break;
        }
        let (i, grouped) = (item.node, item.role.is_some());
        let Some((part, choice, lod)) = role(gltf, item, joints, &mut names) else {
            continue;
        };
        let (node, choice) = (&gltf.nodes[i], parts.choice(part, choice));
        choice.at = choice.at.or_else(|| node.extras["choice"].as_u64());
        let mut mesh = node.mesh.map(|_| i);
        if grouped && choice.name.eq_ignore_ascii_case("blank") && mesh.take().is_some() {
            report.warn(format!("{:?} {BLANK}", node.name));
        }
        if mesh.is_some() || lod > 0 {
            choice.levels.entry(lod).or_default().extend(mesh);
        }
    }
    order::restore(&mut parts.list, record);
    parts.list
}

/// What a node adds to the model, if anything.
fn role(
    gltf: &Gltf,
    item: Named<'_>,
    joints: &HashMap<usize, u8>,
    names: &mut Names,
) -> Option<Role> {
    let node = &gltf.nodes[item.node];
    if attach::is_one(node) || node.mesh.is_some() && physics::is_name(&node.name) {
        return None;
    }
    let Some(mesh) = node.mesh else {
        // An empty is a blank choice only when it is named like one and
        // does not just group other objects.
        let blank = node.children.is_empty() && !joints.contains_key(&item.node);
        return item.role.filter(|_| blank);
    };
    item.role.or_else(|| {
        let mesh = gltf.meshes.get(mesh).map_or("", |m| &m.name);
        let own = Some(item.name).filter(|n| !n.is_empty()).unwrap_or(mesh);
        let own = names.unique(own, "mesh");
        Some((own.clone(), own, 0))
    })
}
