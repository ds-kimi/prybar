use super::generate;
use super::way_out::way_out;
use crate::fixture::json;
use std::path::Path;
use tempfile::tempdir;

const KEY: &str = "sk-very-secret";

/// The message, which never has the key, and what went out.
fn asked(tmp: &Path, key: &str, args: &[&str], code: i32) -> (String, Vec<String>) {
    let (at, heard) = way_out();
    let mut cmd = generate(tmp, "a person waves", args);
    for name in ["ALL_PROXY", "HTTPS_PROXY", "all_proxy", "https_proxy"] {
        cmd.env(name, &at);
    }
    cmd.env_remove("NO_PROXY").env_remove("no_proxy");
    cmd.env("UTHANA_API_KEY", key).env("MESHY_API_KEY", key);
    let r = json(cmd, code);
    assert!(!r.to_string().contains(KEY), "{r}");
    let why = [&r["error"]["message"], &r["failures"][0]["error"]];
    let why = why.into_iter().find_map(|w| w.as_str());
    (why.unwrap().to_owned(), heard.try_iter().collect())
}

#[test]
fn nothing_is_sent_before_a_yes() {
    let tmp = tempdir().unwrap();
    for (args, all) in [
        (
            &["--provider", "uthana", "--seconds", "5", "--seeds", "2"][..],
            ["uthana.com", "about 1.00 USD"],
        ),
        (
            &["--provider", "meshy", "--overwrite"],
            ["3 credits", "replaced"],
        ),
    ] {
        let (why, out) = asked(tmp.path(), KEY, args, 2);
        assert!(all.iter().all(|w| why.contains(w)), "{why}");
        assert!(why.starts_with("nothing was sent yet") && !why.contains("not set yet"));
        assert!(out.is_empty(), "{out:?}");
        assert!(!tmp.path().join("out").exists());
    }
    let (why, _) = asked(tmp.path(), "", &["--provider", "meshy"], 2);
    assert!(why.contains("MESHY_API_KEY is not set yet"), "{why}");
}

/// An order is never made twice, nor by another provider instead.
#[test]
fn a_yes_orders_once_and_only_there() {
    let tmp = tempdir().unwrap();
    for (name, host) in [("uthana", "uthana.com:443"), ("meshy", "api.meshy.ai:443")] {
        let args = ["--provider", name, "--yes", "--seeds", "3"];
        let (why, out) = asked(tmp.path(), KEY, &args, 6);
        assert!(why.contains("before you ask again"), "{why}");
        assert_eq!(out.len(), 1, "{out:?}");
        assert!(out[0].starts_with(&format!("CONNECT {host}")), "{out:?}");
        assert!(!out[0].contains(KEY));
        // Nor by whoever did not wait for the end, whatever they allow.
        let again = [&args[..], &["--overwrite"]].concat();
        let (why, out) = asked(tmp.path(), KEY, &again, 2);
        assert!(why.contains("waves_s1.ordered.txt exists"), "{why}");
        assert!(why.contains("ordered before") && out.is_empty(), "{out:?}");
        std::fs::remove_file(tmp.path().join("out/waves_s1.ordered.txt")).unwrap();
    }
    assert!(!tmp.path().join("m.gguf.args").exists());
}

#[test]
fn what_a_service_cannot_do_is_told_first() {
    let tmp = tempdir().unwrap();
    for (args, code, start) in [
        (
            &["uthana", "--seconds", "3"][..],
            2,
            "seconds: expected 4 to 10",
        ),
        (
            &["meshy", "--seconds", "2.2"],
            2,
            "seconds: expected 2 to 10 in steps",
        ),
        (
            &["meshy", "--path", "0,0", "--path", "0,1"],
            2,
            "path: only",
        ),
        (&["meshy", "--like", "none.mdl"], 3, "not found: none.mdl"),
    ] {
        let args = [&["--yes", "--provider"], args].concat();
        let (why, out) = asked(tmp.path(), KEY, &args, code);
        assert!(why.starts_with(start), "{why}");
        assert!(out.is_empty());
    }
    let (why, out) = asked(tmp.path(), " ", &["--yes", "--provider", "meshy"], 3);
    assert!(why.contains("MESHY_API_KEY") && out.is_empty(), "{why}");
}
