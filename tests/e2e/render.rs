//! Headless renders of real game models with their textures: each one
//! must draw, and the PNGs (four angles per model) go to
//! `PRYBAR_E2E_OUT` (a temporary folder otherwise) to be looked at.
//! Run with `PRYBAR_E2E_GAME_DIR=<.../GarrysMod/garrysmod> cargo test
//! -p prybar-e2e --test render -- --ignored --nocapture`.

use std::path::Path;

use prybar_e2e::models;
use prybar_render::{render, Background, Options};
use prybar_service::model::open;
use prybar_service::texture::{GltfTextures, Sources};

#[test]
#[ignore = "needs real game files: set PRYBAR_E2E_GAME_DIR"]
fn real_models_render_with_their_textures() {
    let Some(game) = std::env::var_os("PRYBAR_E2E_GAME_DIR") else {
        eprintln!("PRYBAR_E2E_GAME_DIR is not set: nothing checked");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let out = std::env::var_os("PRYBAR_E2E_OUT").map_or(tmp.path().to_path_buf(), Into::into);
    std::fs::create_dir_all(&out).unwrap();
    let game = Path::new(&game);
    let mut problems = Vec::new();
    let refs = models::refs(game);
    assert!(!refs.is_empty(), "no known package under {game:?}");
    for r in refs {
        if let Err(e) = check(&r, game, &out) {
            problems.push(format!("{r}: {e}"));
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

const BG: [u8; 4] = [48, 48, 56, 255];

/// Renders `r` as a four-view sheet, writes it, and fails when nothing
/// was drawn or less than 1% of the sheet is covered.
fn check(r: &str, game: &Path, out: &Path) -> Result<(), String> {
    let ir = open(r).map_err(|e| e.to_string())?;
    let sources = Sources::for_model(r, &[game.to_path_buf()]);
    let opts = Options {
        size: 768,
        grid: 4,
        background: Background::Solid(BG),
        ..Options::default()
    };
    let started = std::time::Instant::now();
    let done = render(&ir, &opts, &mut GltfTextures { sources: &sources })?;
    let name = r.rsplit('/').next().unwrap_or(r).replace(".mdl", ".png");
    write(&out.join(&name), &done.image)?;
    let (rep, ms) = (&done.report, started.elapsed().as_millis());
    eprintln!(
        "{name}: {} tris, {ms} ms, missing {:?}",
        rep.triangles, rep.missing
    );
    let covered = done.image.rgba.chunks(4).filter(|p| p != &BG).count();
    if rep.views.iter().any(|v| v.drawn == 0) || covered * 100 < done.image.rgba.len() / 4 {
        return Err(format!(
            "drew too little: {covered} pixels, {:?}",
            rep.views
        ));
    }
    let file = out.join(name.replace(".png", "_posed.png"));
    posed(&ir, &mut GltfTextures { sources: &sources }, &file)
}

/// The middle frame of the middle sequence, one view: the pose path on
/// real skeletons. Models without sequences have nothing to check.
fn posed(ir: &prybar_mdl::ir::ModelIr, src: &mut GltfTextures, file: &Path) -> Result<(), String> {
    if ir.sequences.is_empty() {
        return Ok(());
    }
    let seq = ir.sequences.len() / 2;
    let frames = prybar_scene::pose::animation(ir, seq).map_or(0, |a| a.frames.len());
    let opts = Options {
        size: 384,
        sequence: Some(seq),
        frame: frames as f32 / 2.0,
        ..Options::default()
    };
    let done = render(ir, &opts, src)?;
    write(file, &done.image)?;
    eprintln!(
        "  posed {:?} frame {}: {:?}",
        done.report.sequence, opts.frame, done.report.notes
    );
    Ok(())
}

fn write(file: &Path, img: &prybar_render::Image) -> Result<(), String> {
    std::fs::write(file, img.png()?).map_err(|e| e.to_string())
}
