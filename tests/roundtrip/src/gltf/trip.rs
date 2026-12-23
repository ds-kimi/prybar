use super::read::{Glb, Scene};
use super::{blender, compare, facts, import, like, project};
use prybar_import::Origin;
use prybar_service::model::{export, ExportOptions, GltfOptions};
use rayon::prelude::*;
use std::path::{Path, PathBuf};

/// Differences (empty is a pass) and the measured facts.
type Outcome = Result<(Vec<String>, Vec<String>), String>;

pub fn run(model: &str, out: &Path, includes: bool) -> Outcome {
    let sent = exported(model, out, includes)?;
    let png = |glb: &Path| blender::render(glb, &glb.with_extension("png"));
    let (legs, drawn) = rayon::join(|| legs(&sent), || png(&sent));
    let [back, plain, probe, _] = legs?;
    let pictures = (drawn?, png(&sent.with_extension("back.glb"))?);
    let glb = Glb::read(&sent)?;
    let (a, b) = (Scene::read(&glb)?, Scene::read(&back)?);
    let mut facts = facts::expected(&a, &b, &back);
    facts.extend(facts::defaults(&a, &Scene::read(&plain)?, &plain));
    facts.extend(facts::probe(&probe));
    facts.push(facts::picture(&pictures.0, &pictures.1)?);
    let mut diffs = compare::diff(&a, &b);
    diffs.extend(imported((&a, &glb), &sent)?);
    let mut compiled = None;
    // Included sequences are another model's: `--like` has its own only.
    if !includes {
        let back = sent.with_extension("back.glb");
        diffs.extend(like::check(model, &back)?);
        diffs.extend(project::check(model, &back, &mut compiled)?);
    }
    let broken = facts.iter().filter(|f| !f.1);
    diffs.extend(broken.map(|f| format!("not true: {} ({})", f.0, f.2)));
    let lines = facts.iter().map(facts::line).chain(compiled).collect();
    Ok((diffs, lines))
}

/// What the import makes of each copy Blender gave back.
fn imported(sent: (&Scene, &Glb), file: &Path) -> Result<Vec<String>, String> {
    let recorded = Origin::Recorded;
    let mut out = Vec::new();
    for (tag, origin) in [
        ("back", recorded),
        ("defaults", Origin::Named),
        ("posed", recorded),
    ] {
        let file = file.with_extension(format!("{tag}.glb"));
        let found = import::check(sent, &file, (origin, tag == "posed"))?;
        out.extend(found.iter().map(|d| format!("import of {tag}: {d}")));
    }
    Ok(out)
}

/// The same file through Blender four ways: the settings prybar asks
/// for, Blender's defaults, with test extras added, and saved in a pose.
fn legs(sent: &Path) -> Result<[Glb; 4], String> {
    let blend = sent.with_extension("back.blend").display().to_string();
    let leg = |(tag, extra): (&str, &[&str])| {
        let to = sent.with_extension(format!("{tag}.glb"));
        blender::roundtrip(sent, &to, extra)?;
        Glb::read(&to)
    };
    let all: [(&str, &[&str]); 4] = [
        ("back", &["--blend", &blend]),
        ("defaults", &["--defaults"]),
        ("probe", &["--probe"]),
        ("posed", &["--posed"]),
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
            physics: true,
            ..GltfOptions::default()
        },
        ..ExportOptions::default()
    };
    let report = export(&[model.to_owned()], &opts, &|_| ()).map_err(|e| e.to_string())?;
    match (&report.models[..], &report.failures[..]) {
        ([one], []) => Ok(one.file.clone()),
        ([], [f]) => Err(f.error.clone()),
        (m, f) => Err(format!(
            "--model names {} models; name one",
            m.len() + f.len()
        )),
    }
}
