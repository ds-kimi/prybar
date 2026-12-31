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
