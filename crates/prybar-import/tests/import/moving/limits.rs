//! What studiomdl counts of the shape keys.

use std::sync::Arc;

use prybar_import::{import, Error, NoFiles, Options};
use prybar_mdl::ir::ModelIr;
use prybar_testkit::models::living;

use super::whole;
use crate::support::read;

/// `living` with `count` shape keys, every one on `parts` body parts.
fn many(count: i32, parts: usize) -> ModelIr {
    let mut ir = living();
    ir.flex_descs = (0..=count).map(|i| format!("key{i}")).collect();
    (ir.flex_rules, ir.flex_controllers) = Default::default();
    let mesh = &mut ir.body_parts[0].models[0].meshes[0];
    let mut one = mesh.flexes[1].clone();
    let flexes = (1..=count).map(|desc| {
        one.desc = desc;
        one.clone()
    });
    mesh.flexes = flexes.collect();
    mesh.flex_count = count;
    for n in 1..parts {
        let mut part = ir.body_parts[0].clone();
        part.name = format!("part{n}");
        part.models[0].name = format!("part{n}");
        ir.body_parts.push(part);
    }
    ir
}

/// Sequences name animations by a 16 bit number.
#[test]
fn a_model_with_endless_animations_is_refused() {
    let mut ir = living();
    let file = whole(&ir);
    let one = prybar_mdl::ir::Animation::default();
    ir.animations.resize(40_000, one);
    let opts = Options {
        like: Some(Arc::new(ir)),
        ..Options::default()
    };
    let merged = import(&file.glb(), &mut NoFiles, &opts);
    assert!(matches!(merged, Err(Error::Limit(why)) if why.contains("40000 animations")));
}

/// studiomdl takes 511 on one body part and 255 on each of two, no more:
/// every flexfile adds its base shape.
#[test]
fn flex_frames_are_counted_as_studiomdl_does() {
    for (count, parts, frames) in [(511, 1, 512), (512, 1, 513), (255, 2, 512), (256, 2, 514)] {
        let ir = many(count, parts);
        let file = whole(&ir);
        let report = read(&file).unwrap().report;
        let used = report.limits.iter().find(|l| l.what == "flex frames");
        assert_eq!(used.map(|l| (l.used, l.max)), Some((frames, 512)));
        let over = |w: &String| w.contains("studiomdl stops at 512");
        assert_eq!(report.warnings.iter().any(over), frames > 512, "{count}");
        let opts = Options {
            like: Some(Arc::new(ir)),
            ..Options::default()
        };
        let merged = import(&file.glb(), &mut NoFiles, &opts);
        let refused = matches!(&merged, Err(Error::Limit(why)) if over(why));
        assert_eq!(refused, frames > 512, "{count} {:?}", merged.err());
    }
}
