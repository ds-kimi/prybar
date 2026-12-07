//! Before and after renders of a reskin, and what deps finds in the
//! built folder.

use prybar_service::deps::{deps, DepOrigin, DepsOptions};
use prybar_service::model::{render, RenderOptions};
use std::path::{Path, PathBuf};

/// Renders family `skin` without and with `out`, writes both and their
/// difference into `dir`; the count of changed pixels.
pub fn before_after(arg: &str, skin: usize, out: &Path, dir: &Path) -> usize {
    let ro = |with| RenderOptions {
        size: 512,
        skin,
        with,
        ..Default::default()
    };
    let before = render(arg, &ro(None)).unwrap().png;
    let after = render(arg, &ro(Some(out.to_owned()))).unwrap().png;
    std::fs::write(dir.join("before.png"), &before).unwrap();
    std::fs::write(dir.join("after.png"), &after).unwrap();
    diff(&before, &after, &dir.join("diff.png"))
}

/// Pushes the colour towards red, alpha untouched.
pub fn tint(png: &Path) {
    let mut img = image::open(png).unwrap().into_rgba8();
    img.pixels_mut()
        .for_each(|p| (p[0], p[1], p[2]) = (p[0].saturating_add(120), p[1] / 3, p[2] / 3));
    img.save(png).unwrap();
}

/// Pixels that differ, written white on black to `out`; their count.
fn diff(a: &[u8], b: &[u8], out: &Path) -> usize {
    let (a, b) = (
        image::load_from_memory(a).unwrap().into_rgba8(),
        image::load_from_memory(b).unwrap().into_rgba8(),
    );
    let mut mask = image::GrayImage::new(a.width(), a.height());
    let mut n = 0;
    for ((pa, pb), m) in a.pixels().zip(b.pixels()).zip(mask.pixels_mut()) {
        if pa.0.iter().zip(pb.0).any(|(x, y)| x.abs_diff(y) > 8) {
            (m.0[0], n) = (255, n + 1);
        }
    }
    mask.save(out).unwrap();
    n
}

/// Game paths deps finds in the built folder `out`.
pub fn overrides(arg: &str, game: &Path, out: PathBuf) -> Vec<String> {
    let o = DepsOptions {
        game_dirs: Some(vec![game.to_owned()]),
        with: Some(out),
        ..Default::default()
    };
    let d = deps(&[arg.to_owned()], &o).unwrap();
    let over = d
        .files
        .into_iter()
        .filter(|f| f.origin == DepOrigin::Override);
    over.map(|f| f.path).collect()
}
