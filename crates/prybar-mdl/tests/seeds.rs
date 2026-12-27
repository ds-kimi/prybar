//! The fuzz seeds, whole and damaged. The fuzzer needs nightly and libFuzzer;
//! this keeps its starting points covered by a plain `cargo test`.

use std::path::Path;

/// Runs `parse` on every seed of a format, on the seed cut short at every
/// 16th byte, and on the seed with every 4th byte start set to extremes.
fn sweep(format: &str, parse: impl Fn(&[u8])) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fuzz/corpus")
        .join(format);
    let mut seeds = 0;
    for file in std::fs::read_dir(&dir).unwrap() {
        let good = std::fs::read(file.unwrap().path()).unwrap();
        parse(&good);
        (0..good.len()).step_by(16).for_each(|n| parse(&good[..n]));
        for at in (0..good.len().saturating_sub(3)).step_by(4) {
            for v in [-1i32, i32::MAX, i32::MIN, 0x7fff] {
                let mut bad = good.clone();
                bad[at..at + 4].copy_from_slice(&v.to_le_bytes());
                parse(&bad);
            }
        }
        seeds += 1;
    }
    assert!(seeds > 0, "no seeds in {}", dir.display());
}

#[test]
fn model_seeds() {
    sweep("mdl", |d| {
        let _ = prybar_mdl::inspect(d);
        let _ = prybar_mdl::embedded(d);
    });
}

#[test]
fn animation_seeds() {
    sweep("mdl_ani", |d| {
        let Some((len, rest)) = d.split_first_chunk::<2>() else {
            return;
        };
        let cut = usize::from(u16::from_le_bytes(*len)).min(rest.len());
        let (mdl, ani) = rest.split_at(cut);
        let _ = prybar_mdl::parse_with_ani(mdl, Some(ani));
    });
}

#[test]
fn companion_seeds() {
    sweep("vvd", |d| drop(prybar_mdl::parse_vvd(d)));
    sweep("vtx", |d| drop(prybar_mdl::parse_vtx(d)));
    sweep("phy", |d| drop(prybar_mdl::parse_phy(d)));
}
