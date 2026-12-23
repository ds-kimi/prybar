mod over;

use crate::qc;
use glam::Quat;
use over::over;
pub use over::EXPECTED;
use prybar_import::{import, Import, NoFiles, Options};
use prybar_mdl::ir::{ModelIr, Pose};
use prybar_service::{model, source};
use std::path::Path;
use std::sync::Arc;

/// `file`, an untouched copy of an export of `name`, must give that model
/// back when it is read with it (`--like`), and write the files its QC
/// names.
pub fn check(name: &str, file: &Path) -> Result<Vec<String>, String> {
    let batch = source::expand(name, false).map_err(|e| e.to_string())?;
    let origin = match &batch.package {
        Some(p) => source::Origin::Package(p),
        None => source::Origin::Disk,
    };
    let ir = Arc::new(model::load(origin, &batch.stems[0]).map_err(|e| e.to_string())?);
    let data = std::fs::read(file).map_err(|e| e.to_string())?;
    let read = |opts: &Options| import(&data, &mut NoFiles, opts).map_err(|e| e.to_string());
    let back = read(&Options {
        like: Some(ir.clone()),
        ..Options::default()
    })?;
    let mut out = same(&ir, &back);
    out.extend(qc::looks(&qc::draw(&ir), &qc::draw(&back.ir)).err());
    out.extend(over(&ir, read(&Options::default())?)?);
    Ok(out)
}

fn same(ir: &ModelIr, back: &Import) -> Vec<String> {
    let new = &back.ir;
    let flexes = |m: &ModelIr| -> Vec<_> {
        let models = m.body_parts.iter().flat_map(|p| &p.models);
        let all = models.flat_map(|m| &m.meshes).flat_map(|m| &m.flexes);
        let mut all: Vec<_> = all.map(|f| (f.desc, f.partner)).collect();
        all.sort_unstable();
        all.dedup();
        all
    };
    let solids = |m: &ModelIr| m.physics.as_ref().map_or(0, |p| p.solids.len());
    let checks = [
        ("sequences", text(ir) == text(new)),
        ("animations", moved(ir, new) < 1e-3),
        ("hitboxes", ir.hitbox_sets == new.hitbox_sets),
        ("pose parameters", ir.pose_params == new.pose_params),
        ("IK chains", ir.ik_chains == new.ik_chains),
        ("flex names", ir.flex_descs == new.flex_descs),
        ("flex rules", ir.flex_rules == new.flex_rules),
        ("flex pairs", flexes(ir) == flexes(new)),
        ("solids", solids(ir) == solids(new)),
        ("attachments", ir.attachments.len() == new.attachments.len()),
        ("flags", ir.flags == new.flags),
    ];
    let lost = checks.iter().filter(|c| !c.1);
    let lost = lost.map(|c| format!("--like did not give the {} back", c.0));
    let odd = back.report.notes.iter().filter(|n| n.contains("changed"));
    let warned = back.report.warnings.iter().chain(odd);
    lost.chain(warned.map(|w| format!("--like: {w}"))).collect()
}

/// The sequences as text: some hold NaN, which `==` never finds equal.
fn text(m: &ModelIr) -> String {
    format!("{:?}", m.sequences)
}

/// The largest change of any stored pose.
fn moved(a: &ModelIr, b: &ModelIr) -> f32 {
    let far = |(p, q): (&Pose, &Pose)| {
        let at = p.position.iter().zip(q.position);
        let at = at.map(|(x, y)| (x - y).abs()).fold(0.0, f32::max);
        let turn = Quat::from_array(p.quat).dot(Quat::from_array(q.quat));
        at.max(1.0 - turn.abs())
    };
    if a.animations.len() != b.animations.len() {
        return f32::INFINITY;
    }
    let pairs = a.animations.iter().zip(&b.animations);
    let frames = pairs.flat_map(|(x, y)| x.frames.iter().zip(&y.frames));
    let poses = frames.flat_map(|(x, y)| x.iter().zip(y));
    poses.map(far).fold(0.0, f32::max)
}
