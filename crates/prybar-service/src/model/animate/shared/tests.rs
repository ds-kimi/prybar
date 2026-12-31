use super::*;

/// The model has no such sequence itself: it comes from an earlier spec.
#[test]
fn a_later_spec_finds_what_an_earlier_one_made() {
    let mut ir = prybar_testkit::models::animated();
    let mut shared = Shared {
        all: Some(ir.clone()),
        notes: Vec::new(),
    };
    for spec in [
        r#"{"v": 1, "name": "first", "seconds": 1}"#,
        r#"{"v": 1, "name": "next", "base": {"sequence": "first"}}"#,
    ] {
        let spec = Spec::parse(spec.as_bytes()).unwrap();
        shared.add(&mut ir, &spec).unwrap();
    }
    let has = |m: &ModelIr, n: &str| m.sequences.iter().any(|s| s.name == n);
    let all = shared.whole(&ir);
    assert!(["first", "next"]
        .iter()
        .all(|n| has(&all, n) && has(&ir, n)));
}

/// What the hand is shaped like comes from a shared file, though the model
/// has the base itself, or there is none.
#[test]
fn shapes_come_from_shared_sequences_whatever_the_base_is() {
    let mut ir = prybar_testkit::models::animated();
    let mut all = ir.clone();
    all.sequences[0].name = "shared".into();
    let bone = ir.bones[0].name.clone();
    let mut shared = Shared {
        all: Some(all),
        notes: Vec::new(),
    };
    for base in ["", r#""base": {"sequence": "first"},"#] {
        let name = if base.is_empty() { "first" } else { "next" };
        let spec = format!(
            r#"{{"v": 1, "name": "{name}", "seconds": 1, {base} "hand": [{{"t": 0,
            "bone": "{bone}", "shape": {{"sequence": "shared", "frame": 1}}}}]}}"#
        );
        let spec = Spec::parse(spec.as_bytes()).unwrap();
        shared.add(&mut ir, &spec).unwrap();
    }
}
