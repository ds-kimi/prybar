use prybar_io::{safe_join, safe_name, Cursor, Reader};
use std::path::Path;

#[test]
fn safe_join_rejects_escapes() {
    let root = Path::new("out");
    assert_eq!(
        safe_join(root, "a/b.txt"),
        Some(root.join("a").join("b.txt"))
    );
    assert_eq!(safe_join(root, r"./a\b"), Some(root.join("a").join("b")));
    for bad in ["../x", "a/../../x", "C:/x", "c:x", "", "/", "a\0b"] {
        assert_eq!(safe_join(root, bad), None, "{bad:?}");
    }
}

#[cfg(windows)]
#[test]
fn safe_join_rejects_windows_traps() {
    let root = Path::new("out");
    for bad in [
        "con.lua",
        "lua/NUL",
        "a/com1.txt",
        "x?.vmt",
        "a<b",
        "dir./f",
        "f ",
        "a\u{1}b",
    ] {
        assert_eq!(safe_join(root, bad), None, "{bad:?}");
    }
    assert!(safe_join(root, "lua/console.lua").is_some());
    assert!(safe_join(root, "materials/a.b.vmt").is_some());
}

#[test]
fn safe_name_cleans_titles() {
    assert_eq!(safe_name("Wire / Expression 2", "1"), "Wire _ Expression 2");
    assert_eq!(safe_name("..", "42"), "42");
    assert_eq!(safe_name("CON", "42"), "42");
    assert_eq!(safe_name("", "42"), "42");
    assert_eq!(safe_name(&"x".repeat(200), "1").len(), 64);
    assert_eq!(safe_name("Café ☕", "1"), "Café");
}

#[test]
fn cursor_walks_and_stops_at_end() {
    let data = [b'h', b'i', 0, 7, 0];
    let mut c = Cursor::new(Reader::new(&data), 0);
    assert_eq!(c.cstr(16), Ok("hi"));
    assert_eq!(c.read::<u16>(), Ok(7));
    assert!(c.read::<u8>().is_err());
    assert_eq!(c.pos, 5);
}
