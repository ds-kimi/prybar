use super::model::{at, made, near};

const PUSH: &str =
    "\"seconds\": 1, \"keys\": [{\"t\": 0.4, \"bone\": \"gun\", \"move\": [3, 0, 0]}]";

#[test]
fn a_loop_ends_as_it_starts() {
    let b = made(&format!("{PUSH}, \"loop\": true")).unwrap();
    assert!(b.looping);
    assert_eq!(b.frames[0], b.frames[30]);
    assert!(!near(at(&b, 0, 0), at(&b, 12, 0)));
    assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    // `work` does not end as it starts: closed, and told.
    let b = made("\"base\": {\"sequence\": \"work\"}, \"loop\": true").unwrap();
    for i in 0..5 {
        assert!(near(at(&b, 0, i), at(&b, 10, i)), "bone {i}");
    }
    assert!(b.warnings[0].contains("off at the end"), "{:?}", b.warnings);
}

#[test]
fn the_end_is_the_base_when_asked() {
    let b = made(&format!("{PUSH}, \"end\": \"base\"")).unwrap();
    assert!(near(at(&b, 0, 0), at(&b, 30, 0)) && b.warnings.is_empty());
    // Dropped where the hand is not at the start: brought back.
    let b = made(
        "\"seconds\": 1, \"end\": \"base\", \"keys\": [{\"t\": 0.5, \"bone\": \"shoulder\", \
         \"turn\": {\"axis\": \"x\", \"deg\": 30}}], \"follow\": [{\"bones\": [\"mag\"], \
         \"to\": \"L Hand\", \"till\": 0.5}]",
    )
    .unwrap();
    assert!(near(at(&b, 0, 1), at(&b, 30, 1)));
    assert!(near(at(&b, 16, 1), at(&b, 22, 1)));
    assert!(b.warnings[0].contains("\"mag\""), "{:?}", b.warnings);
}
