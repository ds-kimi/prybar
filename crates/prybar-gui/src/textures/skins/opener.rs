//! Hands a file to the app the system uses for its kind.

use std::io;
use std::path::Path;
use std::process::Command;

/// Tests never start an app.
pub fn launch(path: &Path) -> io::Result<()> {
    if cfg!(test) {
        let found = path.is_file().then_some(());
        return found.ok_or(io::ErrorKind::NotFound.into());
    }
    command(path).spawn().map(drop)
}

/// Explorer takes the path as it is. `cmd /C start` would run what
/// follows an `&` in it, and the path has the name of an opened model.
#[cfg(windows)]
fn command(path: &Path) -> Command {
    use std::os::windows::process::CommandExt as _;
    let mut quoted = std::ffi::OsString::from("\"");
    quoted.push(path);
    quoted.push("\"");
    let mut c = Command::new("explorer.exe");
    c.raw_arg(quoted);
    c
}

#[cfg(not(windows))]
fn command(path: &Path) -> Command {
    let mac = cfg!(target_os = "macos");
    let mut c = Command::new(if mac { "open" } else { "xdg-open" });
    c.arg(path);
    c
}

#[cfg(all(test, windows))]
#[test]
fn a_model_name_never_reaches_a_shell() {
    let c = command(Path::new(r"C:\skins\a&calc,b-1\t 1.png"));
    assert_eq!(c.get_program(), "explorer.exe");
    let args: Vec<_> = c.get_args().collect();
    assert_eq!(args, [r#""C:\skins\a&calc,b-1\t 1.png""#]);
}
