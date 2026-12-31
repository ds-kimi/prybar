//! Services that make a clip for the user's own key. Nothing here asks
//! whether they may: the caller has a yes before it makes one of these.

mod header;
mod key;
mod meshy;
mod place;
mod said;
#[cfg(test)]
mod tests;
mod uthana;
mod wait;
mod web;

pub use key::Key;
pub use meshy::Meshy;
pub use uthana::Uthana;

use said::{lost, refused, turned_down, unsure};
use serde_json::Value;
use wait::passing;

/// An id of theirs goes into an address: only what an id is made of.
fn id(v: &Value) -> Option<&str> {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    let id = v.as_str()?;
    ((1..=100).contains(&id.len()) && id.bytes().all(plain)).then_some(id)
}
