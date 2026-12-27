//! Files made to take all the time or memory there is.

use prybar_export::qc::{qc_files, Names, QcOptions};
use prybar_mdl::ir::{FlexOp, FlexRule};
use prybar_mdl::ModelIr;

fn qc(ir: &ModelIr) -> String {
    let files = qc_files(ir, &Names::new(ir), QcOptions::default());
    files[0].text.clone()
}

/// Each `nway` writes its operands twice: 200 in a row would need more
/// text than there is memory.
#[test]
fn chained_nways_stay_small() {
    let mut ir = super::fixture::ir();
    let mut ops = vec![FlexOp::Fetch(0); 5];
    for _ in 0..200 {
        ops.extend([FlexOp::NWay(0)]);
        ops.extend([FlexOp::Fetch(0); 4]);
    }
    ops.push(FlexOp::NWay(0));
    ir.flex_rules = vec![FlexRule { flex: 0, ops }];
    assert!(qc(&ir).len() < 1 << 20);
}

/// 300,000 flexes no shape backs, each a variable to declare once.
#[test]
fn many_variables_are_declared_once() {
    let mut ir = super::fixture::ir();
    let ops = (100..300_100).flat_map(|i| [FlexOp::FetchFlex(i), FlexOp::FetchFlex(i)]);
    ir.flex_rules = vec![FlexRule {
        flex: 0,
        ops: ops.collect(),
    }];
    let start = std::time::Instant::now();
    assert_eq!(qc(&ir).matches("  localvar flex").count(), 300_000);
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
}

/// A bone studiomdl would give its parent's surface prop says its own,
/// even when that is the model's.
#[test]
fn surface_props_are_told_apart_from_the_parent() {
    let mut ir = super::fixture::ir();
    for (bone, prop) in ir.bones.iter_mut().zip(["metal", "flesh", "metal"]) {
        bone.surface_prop = prop.into();
    }
    let text = qc(&ir);
    assert!(text.contains("$jointsurfaceprop \"head\" \"flesh\"\n"));
    assert!(text.contains("$jointsurfaceprop \"tail\" \"metal\"\n"));
    assert!(!text.contains("$jointsurfaceprop \"root\""));
}
