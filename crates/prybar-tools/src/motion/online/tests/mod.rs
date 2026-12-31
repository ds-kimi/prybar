//! Against a server on this machine that plays the service. No key is spent
//! and nothing leaves.

mod again;
mod key;
mod meshy;
mod server;
mod uthana;

use std::time::Duration;

use super::wait::Patience;
use super::Key;
use crate::motion::{Ask, Made, Provider};

const SECRET: &str = "msy_SeCrEt-123";
const CLIP: &str = "HIERARCHY\nROOT Hips\n";

fn key() -> Key {
    Key::new(SECRET).unwrap()
}

/// Fetching has 20 times `every` in all, and Windows sleeps 15 ms or more.
fn quick() -> Patience {
    Patience {
        every: Duration::from_millis(50),
        most: Duration::from_secs(3),
    }
}

/// The clip, or what the user is told, which never has the key.
fn make(p: &dyn Provider) -> Result<Made, String> {
    let ask = Ask {
        prompt: "a person \"waves\"",
        seconds: 4.5,
        ..Ask::default()
    };
    p.make(&ask, &|_| {}).map_err(|e| {
        let said = format!("{e} {e:?}");
        assert!(!said.contains(SECRET), "{said}");
        e.to_string()
    })
}
