//! Collision pieces a QC does not allow for.

use prybar_testkit::models::living;

use super::odd::folder;
use crate::moving::folder::over;

/// `living` has two collision pieces.
fn warned(inside: &str, pieces: usize) -> Option<String> {
    let mut ir = living();
    let solid = &mut ir.physics.as_mut().unwrap().solids[0];
    let mut all = solid.pieces.clone();
    all.truncate(pieces.min(1));
    while all.len() < pieces {
        let mut next = all[0].clone();
        let by = 20.0 * all.len() as f32;
        let corners = next.triangles.iter_mut().flatten();
        corners.for_each(|p| p[0] += by);
        all.push(next);
    }
    solid.pieces = all;
    let qc = format!("$collisionmodel hull.smd {{ $mass 3 {inside} }}\n");
    let (import, _) = over(&ir, "x.qc", &mut folder(&[("x.qc", &qc)]));
    let mut all = import.report.warnings.into_iter();
    all.find(|w| w.contains("puts one hull"))
}

#[test]
fn too_many_pieces_for_the_qc() {
    assert!(warned("", 1).is_none());
    assert!(warned("", 3).unwrap().contains("3 pieces"));
    assert!(warned("$concave", 40).is_none());
    let said = warned("$concave", 41).unwrap();
    assert!(said.contains("add $maxconvexpieces 41"), "{said}");
    assert!(warned("$concave $maxconvexpieces 41", 41).is_none());
}

/// studiomdl reads `$collisiontext` from the QC itself, never from a file.
#[test]
fn collision_text_names_no_file() {
    let qc = "$collisionmodel hull.smd { $concave }\n$collisiontext\n{\nbreak {\n  \"model\" \"gibs/a\"\n}\n}\n";
    let (import, _) = over(&living(), "x.qc", &mut folder(&[("x.qc", qc)]));
    let said = &import.report.warnings;
    assert!(
        !said.iter().any(|w| w.contains("nothing in the file")),
        "{said:?}"
    );
}
