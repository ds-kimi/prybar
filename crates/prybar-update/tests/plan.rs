use prybar_update::{cached_status, fresh_status, install_plan, Config, Plan};
use std::path::Path;
use std::time::Duration;

#[cfg(unix)]
fn link_dir(real: &Path, link: &Path) {
    std::os::unix::fs::symlink(real, link).expect("symlink");
}

/// A junction, as symlinks need extra rights on Windows.
#[cfg(windows)]
fn link_dir(real: &Path, link: &Path) {
    // `mklink` takes a forward slash for an option.
    let plain = |p: &Path| -> std::path::PathBuf { p.components().collect() };
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/C", "mklink", "/J"]);
    let made = cmd.arg(plain(link)).arg(plain(real)).output();
    let made = made.expect("mklink");
    assert!(made.status.success(), "{made:?}");
}

/// Homebrew on Intel Macs: `/usr/local/bin/prybar` links into the Cellar.
#[test]
fn a_link_into_a_package_manager_gets_its_command() {
    let dir = tempfile::tempdir().expect("tmp");
    let cellar = dir.path().join("Cellar/prybar/0.2/bin");
    std::fs::create_dir_all(&cellar).expect("mkdir");
    std::fs::write(cellar.join("prybar"), b"old").expect("write");
    let bin = dir.path().join("bin");
    link_dir(&cellar, &bin);
    let plan = install_plan(&bin.join("prybar"), "p");
    assert_eq!(plan, Plan::Manual("brew upgrade prybar".into()));
}

/// A clock that was years ahead must not stop checks until that day.
#[test]
fn an_answer_from_the_future_is_not_fresh() {
    let dir = tempfile::tempdir().expect("tmp");
    let entry = r#"{"etag":null,"body":"{\"tag_name\":\"v1.0.0\"}","checked_at":99999999999}"#;
    std::fs::write(dir.path().join("update-check.json"), entry).expect("write");
    let mut cfg = Config::new("0.1.0");
    cfg.cache_dir = Some(dir.path().to_path_buf());
    assert!(cached_status(&cfg).is_some());
    assert!(fresh_status(&cfg, Duration::from_secs(60)).is_none());
}
