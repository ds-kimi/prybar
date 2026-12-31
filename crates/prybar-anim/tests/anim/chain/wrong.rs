use super::rope::rope;
use crate::limb::body::made;

#[test]
fn a_chain_that_cannot_be() {
    let (ir, _) = rope(6);
    let ends = "\"from\": \"rope0\", \"to\": \"rope5\"";
    let pin = |p: &str| format!("{ends}, \"pins\": [{{\"bone\": {p}}}]");
    for (chain, want) in [
        ("\"from\": \"rope0\"", "\"from\" and \"to\""),
        ("\"from\": \"rope5\", \"to\": \"rope0\"", "is not above"),
        ("\"bones\": [\"rope0\", \"rope0\"]", "twice"),
        ("\"bones\": [\"rope0\", \"rop1\"]", "mean \"rope1\"?"),
        ("\"bones\": [\"L Forearm\", \"L Hand\"]", "also bent"),
        (&pin("\"gun\""), "is not in this chain"),
        (&pin("\"rope1\", \"to\": \"rope2\""), "chain itself"),
        (&pin("\"rope1\", \"at\": [0, 0, 0]"), "give \"to\""),
        (
            &pin("\"rope1\", \"from\": 1, \"till\": 0.5"),
            "before it holds",
        ),
        (&format!("{ends}, \"stiffness\": 2"), "from 0 to 1"),
    ] {
        let ask = format!(
            "\"seconds\": 1, \"reach\": [{{\"bone\": \"L Hand\"}}], \"chain\": [{{{chain}}}]"
        );
        let e = made(&ir, &ask).expect_err(chain);
        assert!(e.contains("chain[0]") && e.contains(want), "{chain}\n{e}");
    }
}
