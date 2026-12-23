use std::sync::Arc;

use prybar_import::{import, NoFiles, Options};
use prybar_mdl::ir::ModelIr;
use prybar_testkit::models::living;

use crate::moving::whole;
use crate::support::strip_extras;

/// `living` with one more sequence, as its included model gives it.
fn with_run() -> ModelIr {
    let mut ir = living();
    let mut run = ir.sequences[0].clone();
    let at = usize::try_from(run.anims[0]).unwrap();
    ir.animations.push(ir.animations[at].clone());
    (run.name, run.anims) = ("Run_All".into(), vec![ir.animations.len() as i16 - 1]);
    ir.sequences.push(run);
    ir
}

/// The sequences, notes and warnings of `ir` exported and read back.
fn back(ir: &ModelIr, shared: bool, bare: bool) -> [Vec<String>; 3] {
    let mut file = whole(ir);
    if bare {
        strip_extras(&mut file);
    }
    let opts = Options {
        like: Some(Arc::new(living())),
        shared: shared.then(|| Arc::new(with_run())),
        ..Options::default()
    };
    let back = import(&file.glb(), &mut NoFiles, &opts).unwrap();
    let names = back.ir.sequences.iter().map(|s| s.name.clone());
    [names.collect(), back.report.notes, back.report.warnings]
}

/// Blender drops the record by default, which alone tells the sequences
/// of `$includemodel` files from the model's own.
#[test]
fn included_sequences_stay_in_their_files() {
    let [found, notes, warnings] = back(&with_run(), true, true);
    assert_eq!(found, ["swing", "delta", "post", "look"]);
    let left = |n: &String| n.starts_with("1 animations come");
    assert!(notes.iter().any(left), "{notes:?}");
    let differ = |w: &String| w.contains("differ");
    assert!(!warnings.iter().any(differ), "{warnings:?}");
    assert_eq!(back(&with_run(), false, true)[0].len(), 5);
    // With the record a new action may take an included name.
    assert_eq!(back(&with_run(), true, false)[0].len(), 5);
}

/// The shared one plays, so an edit would be gone without a word.
#[test]
fn an_edited_included_sequence_is_told() {
    let mut ir = with_run();
    let run = ir.animations.last_mut().unwrap();
    run.frames.iter_mut().for_each(|f| f[1].position[1] += 5.0);
    let [found, _, warnings] = back(&ir, true, true);
    assert_eq!(found.len(), 4);
    let told = |w: &String| w.contains("differ") && w.contains("(Run_All)");
    assert!(warnings.iter().any(told), "{warnings:?}");
}
