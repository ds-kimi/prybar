use prybar_anim::{bake, deliver, Spec};
use prybar_mdl::ir::{AutoLayer, Event, Movement};

use crate::model::model;

/// What a compiled model can hold that a new pose must not keep in
/// silence.
#[test]
fn what_would_spoil_it_is_taken_off_and_told() {
    let mut ir = model();
    ir.flags = 0x10;
    ir.sequences[1].auto_layers = vec![AutoLayer::default()];
    ir.sequences[1].activity_weight = 0;
    ir.animations[1].movements = vec![Movement::default()];
    let json = br#"{"v": 1, "name": "work", "base": {"sequence": "work"}, "activity": "ACT_A"}"#;
    let spec = Spec::parse(json).unwrap();
    let baked = bake(&ir, &spec).unwrap();
    assert!(baked.warnings[0].contains("walkframe"));
    let done = deliver((&mut ir, None), &spec, &baked).unwrap();
    assert_eq!((ir.flags, ir.sequences[1].activity_weight), (0, 1));
    assert!(ir.sequences[1].auto_layers.is_empty());
    for word in ["layered", "$staticprop"] {
        assert!(done.warnings.iter().any(|w| w.contains(word)), "{word}");
    }
}

#[test]
fn a_shared_sequence_gives_its_events() {
    let (mut ir, mut all) = (model(), model());
    ir.sequences.truncate(1);
    all.sequences[1].activity_name = "ACT_WORK".into();
    all.sequences[1].events = vec![Event::default()];
    let json = br#"{"v": 1, "name": "work", "base": {"sequence": "work", "speed": 2}}"#;
    let spec = Spec::parse(json).unwrap();
    let baked = bake(&all, &spec).unwrap();
    let done = deliver((&mut ir, Some(&all)), &spec, &baked).unwrap();
    assert!(!done.replaced && done.warnings.iter().any(|w| w.contains("$includemodel")));
    assert_eq!(ir.sequences[1].activity_name, "ACT_WORK");
    assert_eq!(ir.sequences[1].events.len(), 1);
    assert_eq!(ir.sequences[1].anims, vec![2]);
}
