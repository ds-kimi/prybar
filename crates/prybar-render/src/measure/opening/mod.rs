//! Round openings (muzzles, pipes, sockets): closed loops of edges in a
//! plane facing one way whose corners lie on a circle.

mod edges;
mod fit;
mod loops;
mod rank;
mod solve;
mod toward;

pub use rank::find;
pub use toward::{direction, Toward};

use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Opening {
    pub center: [f32; 3],
    /// Unit vector out of the opening.
    pub direction: [f32; 3],
    /// Degrees the rim leans away from facing `direction`; more than a
    /// few is a pipe cut at a slant.
    pub tilt: f32,
    pub radius: f32,
    /// Corners of the loop.
    pub corners: usize,
    /// Largest distance of a corner from the circle, in units.
    pub error: f32,
    /// Free way straight in from the center: 0 is a closed disc (often a
    /// painted-on hole), `None` goes all the way through.
    pub depth: Option<f32>,
    /// Whether nothing of the model is in front of the center.
    pub open: bool,
    /// Of the surface at its rim.
    pub material: String,
    pub bone: String,
}
