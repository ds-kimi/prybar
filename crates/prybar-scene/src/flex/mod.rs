//! Flex (shape key) deltas applied on the CPU to the picked vertices.

mod apply;
#[cfg(test)]
mod tests;
mod weight;

pub use apply::apply;
pub use weight::{ramp, weight};
