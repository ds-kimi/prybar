use std::sync::Arc;

use prybar_import::{import, NoFiles, Options};
use prybar_testkit::models::living;

use crate::moving::whole;
use crate::support::strip_extras;

/// Blender drops the record by default, which alone tells the sequences
/// of `$includemodel` files from the model's own.
#[test]
fn included_sequences_stay_in_their_files() {
    let mut ir = living();
    let mut run = ir.sequences[1].clone();
    run.name = "Run_All".into();
    ir.sequences.push(run);
    let names = |included: &[&str], bare: bool| -> (Vec<String>, Vec<String>) {
        let mut file = whole(&ir);
        if bare {
            strip_extras(&mut file);
        }
        let opts = Options {
            like: Some(Arc::new(living())),
            included: included.iter().map(|n| (*n).to_owned()).collect(),
            ..Options::default()
        };
        let back = import(&file.glb(), &mut NoFiles, &opts).unwrap();
        let names = back.ir.sequences.iter().map(|s| s.name.clone());
        (names.collect(), back.report.notes)
    };
    let own = ["swing", "delta", "post", "look"];
    let (found, notes) = names(&["run_all"], true);
    assert_eq!(found, own);
    assert!(
        notes.iter().any(|n| n.starts_with("1 animations come")),
        "{notes:?}"
    );
    assert_eq!(names(&[], true).0.len(), 5);
    // With the record a new action may take an included name.
    assert_eq!(names(&["run_all"], false).0.len(), 5);
}
