mod common;

use common::{serve, Route};
use prybar_update::{download_pinned, Pinned, UpdateError};

/// `printf hello | shasum -a 256`
const HELLO: &str = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";

fn get(body: &[u8], bytes: u64) -> (Result<(), UpdateError>, Option<Vec<u8>>, usize) {
    let route = Route {
        path: "/model".into(),
        status: 200,
        etag: None,
        body: body.to_vec(),
    };
    let url = serve(vec![route]) + "/model";
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join("motion/model.gguf");
    let file = Pinned {
        url: &url,
        bytes,
        sha256: HELLO,
    };
    let r = download_pinned(&file, &to, &mut |_, _| {});
    let left = std::fs::read_dir(to.parent().unwrap()).unwrap().count();
    (r, std::fs::read(&to).ok(), left)
}

#[test]
fn the_right_file_lands() {
    let (r, file, left) = get(b"hello", 5);
    r.unwrap();
    assert_eq!((file.as_deref(), left), (Some(&b"hello"[..]), 1));
}

/// Neither another file nor a longer one leaves anything behind.
#[test]
fn another_file_does_not() {
    let (r, _, left) = get(b"hellO", 5);
    assert!(matches!(r, Err(UpdateError::BadChecksum(_))), "{r:?}");
    assert_eq!(left, 0);
    let (r, _, left) = get(b"hello, and more", 5);
    assert!(matches!(r, Err(UpdateError::TooLarge(5))), "{r:?}");
    assert_eq!(left, 0);
}
