//! Steam answers some failures with status 200 and an error page.

use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::time::{Duration, SystemTime};

use prybar_workshop::changelog::cached_at;

/// A local server that has only an error page, with status 200.
fn error_server() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/", listener.local_addr().expect("addr"));
    std::thread::spawn(move || {
        for mut conn in listener.incoming().flatten() {
            let _ = conn.read(&mut [0u8; 2048]);
            let head = "HTTP/1.1 200 OK\r\nContent-Length: 12\r\nConnection: close\r\n\r\n";
            let _ = conn.write_all(format!("{head}<h1>Oops</h1").as_bytes());
        }
    });
    url
}

#[test]
fn an_error_page_is_not_kept_and_never_replaces_a_good_copy() {
    let url = error_server();
    let dir = tempfile::tempdir().expect("tempdir");
    let file = dir.path().join("7.html");
    assert!(cached_at(&url, &file).expect("page").changes.is_empty());
    assert!(!file.exists(), "asked again next time, not in a day");
    let page = "<div class=\"changelog headline\">Update: 1 Jan</div><p id=\"1\">hi</p>";
    std::fs::write(&file, page).expect("old copy");
    let old = SystemTime::now() - Duration::from_secs(3 * 86_400);
    let open = std::fs::File::options().write(true).open(&file);
    open.and_then(|f| f.set_modified(old)).expect("age");
    let log = cached_at(&url, &file).expect("old copy");
    assert!(log.stale && log.changes.len() == 1);
    assert_eq!(std::fs::read_to_string(&file).expect("kept"), page);
}
