use super::{key, Key, SECRET};
use crate::motion::online::Meshy;

#[test]
fn a_key_is_never_shown() {
    let shown = format!("{:?} {:?}", key(), Meshy::new(key()));
    assert!(!shown.contains(SECRET), "{shown}");
    let said = key().hide(&format!("{SECRET} bXN5X1NlQ3JFdC0xMjM6 \x1b[31m"));
    assert_eq!(said, "*** ***  [31m");
}

#[test]
fn what_is_no_key_is_refused() {
    for text in ["", "  ", "two words", "line\nbreak", "clé"] {
        assert!(Key::new(text).is_none(), "{text}");
    }
    assert!(Key::new(&"x".repeat(513)).is_none());
    assert!(Key::new(" ok \n").is_some());
}

/// The place a clip is at decides whether the key goes there.
#[test]
fn only_known_places_are_asked() {
    let web = Meshy::new(key()).web;
    let at = |url: &str| web.allowed(url).ok();
    assert_eq!(at("https://api.meshy.ai/x"), Some(true));
    assert_eq!(at("https://assets.meshy.ai/x?a=b"), Some(false));
    for url in [
        "http://assets.meshy.ai/x",
        "https://api.meshy.ai@evil.example/x",
        "https://api.meshy.ai.evil.example/x",
        "file:///etc/passwd",
        "",
    ] {
        assert_eq!(at(url), None, "{url}");
    }
}
