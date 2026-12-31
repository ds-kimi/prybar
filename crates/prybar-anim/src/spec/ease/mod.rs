mod read;

use super::check::within;
use crate::Error;

/// How a value gets from one key to the next.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Ease {
    Linear,
    /// Starts slowly.
    In,
    /// Ends slowly.
    Out,
    #[default]
    InOut,
    /// Waits, then jumps.
    Hold,
    /// Fast, a little too far, and back.
    Snap,
    /// A curve from 0,0 to 1,1 with two handles, `[x1, y1, x2, y2]`: x is
    /// time, y the way. A y below 0 draws back first, one above 1 goes too
    /// far.
    Curve([f64; 4]),
}

impl Ease {
    /// Handles outside of the time between the keys would go back in it.
    pub(super) fn check(&self, at: &str) -> Result<(), Error> {
        let Ease::Curve(c) = self else { return Ok(()) };
        let ends = [(0.0, 1.0), (-3.0, 4.0), (0.0, 1.0), (-3.0, 4.0)];
        let mut each = c.iter().zip(ends);
        each.try_for_each(|(&n, (min, max))| within(&format!("{at}.ease"), n, min, max))
    }
}
