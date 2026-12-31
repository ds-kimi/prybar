use std::f64::consts::TAU;

use crate::bake::chain::{Chain, Moving};

/// How a chain comes to rest before the start.
#[derive(Clone, Copy)]
pub struct Rest {
    pub long: f64,
    pub drag: f64,
}

impl Chain {
    /// `None` if it does not start at rest, or would never stop falling.
    pub fn rest(&self, next: &Moving, long: &[f64]) -> Option<Rest> {
        let held = next.pins.iter().any(Option::is_some) || self.spring > 0.0;
        let lies = self.floor.is_finite() && self.fall >= 0.0;
        if !self.rests || !(held || lies || self.fall == 0.0) {
            return None;
        }
        // As a pendulum of its length. Twice that is the drag with which it
        // is still the soonest, whatever its own is.
        let (all, own) = (long.iter().sum::<f64>(), TAU * self.spring);
        let sways = (self.fall.abs() / all.max(1e-3) + 0.3 * own * own).sqrt();
        let sways = sways.max(0.4);
        Some(Rest {
            long: (8.0 / sways).clamp(8.0, 20.0),
            drag: 2.0 * sways,
        })
    }
}
