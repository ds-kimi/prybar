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
