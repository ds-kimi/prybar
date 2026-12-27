use prybar_service::ServiceError;
use serde::Serialize;
use std::io::{ErrorKind, Write};

/// `--json` prints exactly one JSON document on stdout per run, so an
/// agent can parse it whole; progress and human text never mix in.
pub struct Output {
    pub json: bool,
    pub quiet: bool,
}

impl Output {
    pub fn emit<T: Serialize>(&self, value: &T, text: impl FnOnce(&T) -> String) {
        if self.json {
            match serde_json::to_string_pretty(value) {
                Ok(s) => stdout(
                    &(s + "
"),
                ),
                Err(e) => eprintln!("error: cannot encode output: {e}"),
            }
        } else if !self.quiet {
            stdout(&text(value));
        }
    }

    /// Progress goes to stderr so it never corrupts stdout.
    pub fn progress(&self, msg: &str) {
        if !self.quiet {
            eprintln!("{msg}");
        }
    }

    /// Prints the error and returns its exit code.
    pub fn error(&self, e: &ServiceError) -> u8 {
        let code = e.exit_code() as u8;
        if self.json {
            let doc = serde_json::json!({ "error": { "message": e.to_string(), "code": code } });
            stdout(&format!(
                "{doc}
"
            ));
        } else {
            eprintln!("error: {e}");
        }
        code
    }
}

/// `print!` panics when the reader has gone (`prybar list pak | head`),
/// which would turn a finished command into a crash.
fn stdout(text: &str) {
    let mut out = std::io::stdout().lock();
    let done = out.write_all(text.as_bytes()).and_then(|()| out.flush());
    match done {
        Err(e) if e.kind() != ErrorKind::BrokenPipe => eprintln!("error: cannot write output: {e}"),
        _ => {}
    }
}
