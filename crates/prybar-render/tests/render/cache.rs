//! One texture spelled two ways is read and decoded once.

use prybar_mdl::ir::ModelIr;
use prybar_render::{render, Alpha, MaterialInfo, Textures};

use super::{fixtures, small};

/// Every material names the same texture with a different spelling;
/// counts the reads.
struct Spellings(usize);

impl Textures for Spellings {
    fn material(&mut self, _ir: &ModelIr, index: usize) -> Result<MaterialInfo, String> {
        let base = ["Models/T0", "models\\t0", "models/./x/../t0"][index % 3];
        let info = MaterialInfo {
            base: Some(base.into()),
            alpha: Alpha::Opaque,
            ..MaterialInfo::default()
        };
        Ok(info)
    }

    fn vtf(&mut self, _path: &str) -> Result<Vec<u8>, String> {
        self.0 += 1;
        Ok(fixtures::solid([90, 90, 90, 255]))
    }
}

#[test]
fn one_texture_spelled_three_ways_is_read_once() {
    let mut src = Spellings(0);
    let out = render(&fixtures::cube(), &small(), &mut src).unwrap();
    assert_eq!(src.0, 1);
    assert!(out.report.missing.is_empty());
}
