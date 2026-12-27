//! What the Workshop makes of the picked preview file, read once per
//! version of the file: the popup redraws on every hover.

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use prybar_workshop::preview::{describe, PreviewInfo};

type Info = Result<PreviewInfo, String>;
/// Path, time and size: the user saves over the file to fix it.
type Key = (PathBuf, Option<(SystemTime, u64)>);

thread_local! {
    static LAST: RefCell<Option<(Key, Info)>> = const { RefCell::new(None) };
}

pub fn described(path: &Path) -> Info {
    let file = std::fs::metadata(path).ok();
    let file = file.and_then(|m| Some((m.modified().ok()?, m.len())));
    let key = (path.to_owned(), file);
    LAST.with_borrow_mut(|last| {
        if let Some((_, info)) = last.as_ref().filter(|(k, _)| *k == key) {
            return info.clone();
        }
        let info = describe(path);
        *last = Some((key, info.clone()));
        info
    })
}

/// The popup told the user to fix the image, then kept saying so.
#[test]
fn a_saved_over_file_is_read_again() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("preview.png");
    std::fs::write(&path, b"not an image").expect("written");
    assert!(described(&path).is_err());
    let png = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/prybar.png");
    std::fs::copy(png, &path).expect("copied");
    assert!(described(&path).is_ok());
}
