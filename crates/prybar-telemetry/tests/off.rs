//! Off means off: while a send is running, and under a kill switch.

use prybar_telemetry::{flush, report, Event, Store};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

static STORE: OnceLock<Store> = OnceLock::new();
static CALLS: AtomicUsize = AtomicUsize::new(0);

/// The switch in Settings deletes the queue while the launch send runs.
#[test]
fn turning_off_stops_a_send_already_running() {
    let dir = tempfile::tempdir().expect("tmp");
    let store = STORE.get_or_init(|| Store::new(dir.path().join("t")));
    for _ in 0..3 {
        store.queue(&Event::app_start("0.1.0")).expect("queued");
    }
    let sent = flush(store, "https://c.invalid/e", |_, _| {
        CALLS.fetch_add(1, Ordering::SeqCst);
        STORE
            .get()
            .map_or(Ok(()), Store::drop_queue)
            .map_err(|e| e.to_string())
    });
    assert_eq!((sent, CALLS.load(Ordering::SeqCst)), (1, 1));
}

/// Not a test: panics with the hook installed, for the one below.
#[test]
#[ignore = "started by a_kill_switch_keeps_crashes_out_of_the_queue"]
fn panics() {
    let dir = std::env::var_os("OFF_TEST_DIR").expect("dir");
    report::install(Store::new(dir.into()), "0.1.0");
    panic!("boom");
}

#[test]
fn a_kill_switch_keeps_crashes_out_of_the_queue() {
    let queued = |switch: &str| {
        let dir = tempfile::tempdir().expect("tmp");
        std::process::Command::new(std::env::current_exe().expect("exe"))
            .args(["--ignored", "--exact", "panics"])
            .env("OFF_TEST_DIR", dir.path())
            .env("PRYBAR_TELEMETRY", switch)
            .env_remove("CI")
            .env_remove("DO_NOT_TRACK")
            .output()
            .expect("runs");
        Store::new(dir.path().to_path_buf()).pending().len()
    };
    assert_eq!(queued("1"), 1, "the hook works");
    assert_eq!(queued("0"), 0);
}
