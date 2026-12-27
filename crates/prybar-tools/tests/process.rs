//! How tools are started and stopped on Windows.
#![cfg(windows)]

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use prybar_tools::{process, ToolError};

/// Set in the copy of this test that runs without a console.
const INNER: &str = "PRYBAR_TEST_NO_CONSOLE";
/// Prints the console window handle: 0 when there is no window.
const ASK: &str = "Add-Type -Name W -Namespace P -MemberDefinition \
    '[DllImport(\"kernel32.dll\")] public static extern System.IntPtr GetConsoleWindow();'; \
    'window=' + [P.W]::GetConsoleWindow()";

/// The desktop app has no console: each tool it starts would open a
/// console window of its own.
#[test]
fn a_tool_started_without_a_console_opens_no_window() {
    const DETACHED_PROCESS: u32 = 8;
    if std::env::var_os(INNER).is_none() {
        let mut again = Command::new(std::env::current_exe().unwrap());
        again.args([
            "--exact",
            "a_tool_started_without_a_console_opens_no_window",
        ]);
        again.env(INNER, "1").creation_flags(DETACHED_PROCESS);
        let out = again.output().unwrap();
        assert!(out.status.success(), "{out:?}");
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", ASK]);
    let log = tmp.path().join("log");
    let never = AtomicBool::new(false);
    let (ok, said) = process::run(&mut cmd, &log, Duration::from_secs(90), &never).unwrap();
    let said = String::from_utf8_lossy(&said);
    assert!(ok && said.contains("window=0"), "{said}");
}

/// A deadline ends what the tool started too.
#[test]
fn a_deadline_leaves_no_child_running() {
    let tmp = tempfile::tempdir().unwrap();
    let tool = tmp.path().join("tool.cmd");
    let body = "@cmd /c \"ping -n 5 127.0.0.1 >nul && echo late >late.txt\"\r\n";
    std::fs::write(&tool, body).unwrap();
    let mut cmd = Command::new(&tool);
    cmd.current_dir(tmp.path());
    let start = Instant::now();
    let limit = Duration::from_secs(1);
    let e = process::run(
        &mut cmd,
        &tmp.path().join("log"),
        limit,
        &AtomicBool::new(false),
    );
    assert!(matches!(e, Err(ToolError::Timeout(1))), "{e:?}");
    std::thread::sleep(Duration::from_secs(7).saturating_sub(start.elapsed()));
    assert!(!tmp.path().join("late.txt").exists(), "ping went on");
}
