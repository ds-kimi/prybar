use prybar_anim::{spec::SCHEMA, Spec};

#[test]
fn the_schema_has_only_good_examples() {
    let all: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    for (name, spec) in all["examples"].as_object().unwrap() {
        let read = Spec::parse(spec.to_string().as_bytes());
        assert!(read.is_ok(), "{name}: {read:?}");
        for field in spec.as_object().unwrap().keys() {
            assert!(all["fields"].get(field).is_some(), "{name}: {field}");
        }
    }
}

#[test]
fn the_bones_examples_are_good_too() {
    let all: serde_json::Value = serde_json::from_str(SCHEMA).unwrap();
    for (name, spec) in all["bones"]["examples"].as_object().unwrap() {
        let read = prybar_anim::bones::BonesSpec::parse(spec.to_string().as_bytes());
        assert!(read.is_ok(), "{name}: {read:?}");
        for field in spec["bones"][0].as_object().unwrap().keys() {
            assert!(
                all["bones"]["fields"].get(field).is_some(),
                "{name}: {field}"
            );
        }
    }
}

/// The recipes of the guide: whoever copies one gets a spec that is read.
#[test]
fn the_guide_has_only_good_recipes() {
    const GUIDE: &str = include_str!("../../../../plugins/prybar/skills/prybar/animate.md");
    // A checkout on Windows may have other line ends.
    let guide = GUIDE.replace("\r\n", "\n");
    let blocks: Vec<&str> = guide.split("```json\n").skip(1).collect();
    assert!(blocks.len() > 10);
    for block in blocks {
        let json = block.split("```").next().unwrap();
        let bones = json.starts_with("{ \"v\": 1,\n  \"bones\"");
        let read = if bones {
            prybar_anim::bones::BonesSpec::parse(json.as_bytes()).map(|_| ())
        } else {
            Spec::parse(json.as_bytes()).map(|_| ())
        };
        assert!(read.is_ok(), "{read:?} in {json}");
    }
}
