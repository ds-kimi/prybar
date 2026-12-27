//! Names a panic message can carry past a word-by-word filter.

use prybar_telemetry::report::message;

#[test]
fn message_drops_names_with_spaces_apostrophes_and_digits() {
    let cases = [
        (
            r"cannot open C:\My Secret Project\old props\big crate.mdl at line 3",
            "cannot open <path> at line 3",
        ),
        ("can't read 'secret model' now", "can't read <redacted> now"),
        ("bad name 'bob's crate' here", "bad name <redacted> here"),
        (r#"no "secret \" model" here"#, "no <redacted>"),
        ("cut in `secret model", "cut in <redacted>"),
        ("missing secret.mp3, crate.mdl:12", "missing <file> <file>"),
        ("from 1.0.0.1:80", "from <number>"),
        ("1.5f of v0.3 don't match", "1.5f of v0.3 don't match"),
    ];
    for (raw, want) in cases {
        assert_eq!(message(raw, None), want, "{raw}");
    }
}
