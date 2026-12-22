use super::read::{Glb, Scene};
use super::{blender, compare, facts};
use crate::picture;
use prybar_service::model::{export, ExportOptions, GltfOptions};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

/// Differences (empty is a pass) and the measured facts.
type Outcome = Result<(Vec<String>, Vec<String>), String>;

pub fn run(model: &str, out: &Path, includes: bool) -> Outcome {
    let sent = exported(model, out, includes)?;
    let png = |glb: &Path| blender::render(glb, &glb.with_extension("png"));
    let (legs, drawn) = rayon::join(|| legs(&sent), || png(&sent));
    let [back, plain, probe] = legs?;
    let changed = picture::diff(&drawn?, &png(&sent.with_extension("back.glb"))?)?;
    let (a, b) = (Scene::read(&Glb::read(&sent)?)?, Scene::read(&back)?);
    let mut facts = facts::expected(&a, &b, &back);
    facts.extend(facts::defaults(&a, &Scene::read(&plain)?, &plain));
    facts.extend(facts::probe(&probe));
    facts.push((
        "renders the same",
        changed <= picture::LIMIT,
        format!("{:.2}% of pixels changed", changed * 100.0),
    ));
    let mut diffs = compare::diff(&a, &b);
    let broken = facts.iter().filter(|f| !f.1);
    diffs.extend(broken.map(|f| format!("not true: {} ({})", f.0, f.2)));
    let lines = facts.iter().map(facts::line).collect();
    Ok((diffs, lines))
}

/// The same file through Blender three ways: the settings prybar asks
/// for, Blender's defaults, and with test extras added.
fn legs(sent: &Path) -> Result<[Glb; 3], String> {
    let leg = |(tag, extra): (&str, &[&str])| {
        let to = sent.with_extension(format!("{tag}.glb"));
        blender::roundtrip(sent, &to, extra)?;
        Glb::read(&to)
    };
    let all: [(&str, &[&str]); 3] = [
        ("back", &[]),
        ("defaults", &["--defaults"]),
        ("probe", &["--probe"]),
    ];
    let done = all.into_par_iter().map(leg);
    let done = done.collect::<Result<Vec<_>, String>>()?;
    done.try_into()
        .map_err(|_| "a Blender run is missing".into())
}

fn exported(model: &str, out: &Path, includes: bool) -> Result<PathBuf, String> {
    let opts = ExportOptions {
        out: out.to_owned(),
        flat: true,
        no_includes: !includes,
        gltf: GltfOptions {
            lods: true,
            ..GltfOptions::default()
        },
        ..ExportOptions::default()
    };
    let report = export(&[model.to_owned()], &opts, &|_| ()).map_err(|e| e.to_string())?;
    match (report.models.into_iter().next(), report.failures.first()) {
        (Some(m), _) => Ok(m.file),
        (None, Some(f)) => Err(f.error.clone()),
        (None, None) => Err("nothing exported".into()),
    }
}
