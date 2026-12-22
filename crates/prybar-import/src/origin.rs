use glam::DQuat;
use prybar_gltf::convention::{
    parse_choice, Record, EXTRAS_KEY, MAX_COPIES, METERS_PER_UNIT, ROOT_ROTATION,
};
use prybar_gltf::Units;

use crate::read::Gltf;
use crate::report::ImportReport;
use crate::tree::Tree;

/// Where the file comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    /// Our export, with its data string.
    Recorded,
    /// Our export by its names and root transform; the string was lost.
    Named,
    Foreign,
}

const LOST: &str =
    "The file looks like a prybar export without its custom properties: bone order, \
     LOD distances, $cdmaterials and flags use defaults. In Blender, turn on Include > Custom \
     Properties when exporting";

/// Tells the origin, the data string and the unit the file is in.
pub fn find(
    gltf: &Gltf,
    tree: &Tree,
    report: &mut ImportReport,
) -> (Origin, Option<Record>, Units) {
    let shown = &tree.order[..tree.shown];
    if let Some(record) = recorded(gltf, shown, report) {
        let units = record.units;
        return (Origin::Recorded, Some(record), units);
    }
    let ours =
        |&&i: &&usize| gltf.nodes[i].mesh.is_some() && parse_choice(&gltf.nodes[i].name).is_some();
    let units = shown.iter().find(ours).and_then(|&i| {
        // A skinned mesh goes where its armature is, not its own node.
        let skin = gltf.nodes[i].skin.and_then(|s| gltf.skins.get(s));
        let from = skin.and_then(|s| s.joints.first()).copied().unwrap_or(i);
        let root = tree.ancestors(from).last().unwrap_or(from);
        root_units(gltf, root)
    });
    match units {
        Some(Units::Source) => {
            report.warn(format!(
                "{LOST}. Its size says it was exported in Source units"
            ));
        }
        Some(Units::Meters) => report.warn(LOST),
        None => return (Origin::Foreign, None, Units::Meters),
    }
    (Origin::Named, None, units.unwrap_or_default())
}

fn recorded(gltf: &Gltf, shown: &[usize], report: &mut ImportReport) -> Option<Record> {
    let texts = shown
        .iter()
        .filter_map(|&i| gltf.nodes[i].extras.get(EXTRAS_KEY)?.as_str());
    // The cap keeps a hostile file from having thousands parsed.
    for text in texts.take(MAX_COPIES) {
        match Record::parse(text) {
            Ok(record) => return Some(record),
            Err(why) => report.warn(format!("prybar's own data in the file is ignored: {why}")),
        }
    }
    None
}

/// The unit whose conversion `root` carries, if it is one of ours.
fn root_units(gltf: &Gltf, root: usize) -> Option<Units> {
    let node = gltf.nodes.get(root)?;
    let ours = DQuat::from_array(ROOT_ROTATION.map(f64::from));
    let turn = DQuat::from_array(node.rotation?);
    let turned = turn.dot(ours).abs() > 1.0 - 1e-4;
    let scale = node.scale.map_or(1.0, |s| s[0]);
    let near = |x: f64| (scale / x - 1.0).abs() < 1e-3;
    match turned {
        true if near(METERS_PER_UNIT) => Some(Units::Meters),
        true if near(1.0) => Some(Units::Source),
        _ => None,
    }
}
