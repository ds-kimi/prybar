//! Services that make a clip for the user's own key. Nothing here asks
//! whether they may: the caller has a yes before it makes one of these.

mod header;
mod key;
mod meshy;
mod place;
#[cfg(test)]
mod tests;
mod uthana;
mod wait;
mod web;

pub use key::Key;
pub use meshy::Meshy;
pub use uthana::Uthana;

use serde_json::Value;

use crate::ToolError;

/// An id of theirs goes into an address: only what an id is made of.
fn id(v: &Value) -> Option<&str> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    let id = v.as_str()?;
    ((1..=100).contains(&id.len()) && id.bytes().all(plain)).then_some(id)
}

/// What a refusal means for the user. `said` is the service's own reason.
fn refused(status: u16, said: &str) -> String {
    let what = match status {
        401 => "the key was refused",
        402 => "no credit, or a plan without this",
        403 => "not allowed: the prompt or the key",
        429 => "too many at once, or too fast",
        _ => return format!("HTTP {status}: {said}"),
    };
    format!("{what} (HTTP {status}): {said}")
}

/// A job that was ordered may be paid: say where it is.
fn lost(site: &str, job: &str, why: &str) -> ToolError {
    ToolError::Motion(format!(
        "{why}. It was ordered as {job} and may be paid: look at {site} before you ask again"
    ))
}

/// No answer to an order says nothing about whether it was taken.
fn unsure(site: &str, why: &str) -> ToolError {
    ToolError::Motion(format!(
        "no answer to the order ({why}). It may have been taken: look at {site} before you ask again"
    ))
}
