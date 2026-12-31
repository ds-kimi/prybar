use prybar_anim::{bake, deliver, Delivered, Spec};
use prybar_mdl::ir::{Event, ModelIr};
use prybar_scene::pose;

use crate::model::model;

fn put(ir: &mut ModelIr, body: &str) -> Result<Delivered, String> {
    let json = format!("{{\"v\": 1, {body}}}");
    let spec = Spec::parse(json.as_bytes()).map_err(|e| e.to_string())?;
    let baked = bake(ir, &spec).map_err(|e| e.to_string())?;
    deliver((ir, None), &spec, &baked).map_err(|e| e.to_string())
}

fn old() -> ModelIr {
    let mut ir = model();
    ir.sequences[1].activity_name = "ACT_WORK".into();
    ir.sequences[1].events = vec![Event {
        cycle: 0.5,
        event: 5004,
        ..Event::default()
    }];
    ir
}

#[test]
fn the_same_name_replaces_and_keeps_the_rest() {
    let mut ir = old();
    let done = put(
        &mut ir,
        "\"name\": \"WORK\", \"seconds\": 1, \"fade_in\": 0",
    )
    .unwrap();
    assert_eq!((done.name.as_str(), done.replaced), ("work", true));
    assert!(done.warnings[0].contains("events"), "{:?}", done.warnings);
    assert_eq!((ir.sequences.len(), ir.animations.len()), (2, 2));
    assert_eq!(ir.sequences[1].activity_name, "ACT_WORK");
    assert_eq!(ir.sequences[1].events, old().sequences[1].events);
    assert_eq!(ir.sequences[0], old().sequences[0]);
    assert_eq!(ir.animations[0], old().animations[0]);
    assert_eq!(ir.animations[1].frames.len(), 31);
}

#[test]
fn a_new_one_has_what_the_spec_gives() {
    let mut ir = old();
    let all = "\"name\": \"new\", \"base\": {\"sequence\": \"work\"}, \"activity\": \"ACT_NEW\", \
               \"events\": [{\"t\": 0.449, \"sound\": \"A.B\"}, {\"t\": 0, \"name\": \"AE_X\", \"options\": \"7\"}]";
    assert!(!put(&mut ir, all).unwrap().replaced);
    let s = &ir.sequences[2];
    let frames: Vec<f32> = s.events.iter().map(|e| e.cycle * 10.0).collect();
    assert_eq!((frames[0], frames[1].round()), (0.0, 9.0));
    assert_eq!(
        (s.events[0].name.as_str(), s.events[1].event),
        ("AE_X", 5004)
    );
    assert_eq!(s.activity_name, "ACT_NEW");
    // The same poses as what it is made of.
    let (a, b) = (
        pose::sample(&ir, 1, 7.0).unwrap(),
        pose::sample(&ir, 2, 7.0).unwrap(),
    );
    for (a, b) in a.iter().zip(&b) {
        assert!((0..3).all(|i| (a.position[i] - b.position[i]).abs() < 1e-5));
    }
    let late = "\"name\": \"new\", \"seconds\": 1, \"events\": [{\"t\": 1.1, \"id\": 1}]";
    assert!(put(&mut ir, late).unwrap_err().contains("past the end"));
    let both =
        "\"name\": \"n\", \"seconds\": 1, \"events\": [{\"t\": 0, \"id\": 1, \"sound\": \"a\"}]";
    assert!(put(&mut ir, both).unwrap_err().contains("events[0]"));
}
