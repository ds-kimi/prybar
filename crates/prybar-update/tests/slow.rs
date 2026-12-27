//! Links slower than the check timeout, and servers that go silent.

mod common;

use common::fixture::{signed_release, tarball, Faults};
use prybar_update::{download_verified, UpdateError, Verified};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::Duration;

/// Serves the archive in `parts` pieces, `gap` apart, then keeps the last
/// `held` bytes back until the client leaves.
fn drip(body: Vec<u8>, parts: usize, gap: Duration, held: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/slow", listener.local_addr().expect("addr"));
    std::thread::spawn(move || {
        let (mut s, _) = listener.accept().expect("accept");
        let _ = s.read(&mut [0u8; 4096]);
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
        let _ = s.write_all(head.as_bytes());
        let sent = &body[..body.len() - held];
        for part in sent.chunks(sent.len().div_ceil(parts)) {
            let _ = s.write_all(part);
            std::thread::sleep(gap);
        }
        let _ = s.read(&mut [0u8; 16]);
    });
    url
}

fn download(gap: Duration, held: usize) -> Result<Verified, UpdateError> {
    let archive = tarball("prybar", b"new");
    let url = drip(archive.clone(), 8, gap, held);
    let (mut cfg, release) = signed_release(archive, Faults::default());
    cfg.timeout = Duration::from_millis(500);
    let mut asset = release.assets[0].clone();
    asset.url = url;
    download_verified(&cfg, &release, &asset, &mut |_, _| {})
}

#[test]
fn a_download_may_take_longer_than_the_check_timeout() {
    download(Duration::from_millis(200), 0).expect("slow but alive");
}

#[test]
fn a_silent_server_is_given_up() {
    let got = download(Duration::ZERO, 5);
    assert!(matches!(got, Err(UpdateError::Network(_))), "{got:?}");
}
