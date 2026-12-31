use prybar_mdl::ir::ModelIr;

use super::things::cupboard;
use super::with;

fn refused(cases: &[(&str, &str)]) {
    for (json, say) in cases {
        let why = with(&mut cupboard(), json).unwrap_err();
        assert!(why.contains(say), "{json}: {why}");
    }
}

#[test]
fn mistakes_name_the_place_and_what_there_is() {
    refused(&[
        (
            r#"[{"name": "a", "take": [{"pieces": [9]}]}]"#,
            "are 1 to 3",
        ),
        (
            r#"[{"name": "a", "take": [{"material": "bras"}]}]"#,
            "mean \"brass\"",
        ),
        (
            r#"[{"name": "a", "take": [{"pieces": [1], "material": "brass"}]}]"#,
            "add up",
        ),
        (r#"[{"name": "a", "parent": "rot"}]"#, "mean \"root\""),
        (r#"[{"name": "a", "attachments": ["x"]}]"#, "attachments[0]"),
        (r#"[{"name": "root"}]"#, "there is a bone"),
        (
            r#"[{"name": "a", "chain": 64}, {"name": "b", "chain": 64}]"#,
            "allows 128",
        ),
    ]);
    let why = with(&mut ModelIr::default(), r#"[{"name": "a"}]"#).unwrap_err();
    assert!(why.contains("no bone"), "{why}");
}

#[test]
fn a_bad_file_is_refused_without_the_model() {
    refused(&[
        ("[]", "bones: needs 1"),
        (r#"[{"name": "model"}]"#, "bones[0].name"),
        (r#"[{"name": "a", "hinge": 1}]"#, "hinge"),
        (r#"[{"name": "a", "take": [{}]}]"#, "take[0]: names nothing"),
        (r#"[{"name": "a", "chain": 1}]"#, "chain"),
        (
            r#"[{"name": "a", "chain": 3, "pivot": [0, 0, 0]}]"#,
            "one of",
        ),
        (
            r#"[{"name": "a", "chain": 3, "axis": [0, 0, 0]}]"#,
            "direction",
        ),
        (r#"[{"name": "a", "pivot": [1e9, 0, 0]}]"#, "number over"),
    ]);
}
