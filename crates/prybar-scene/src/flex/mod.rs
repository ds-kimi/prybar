//! Flex (shape key) deltas applied on the CPU to the picked vertices.

mod apply;
#[cfg(test)]
mod tests;

pub use apply::{apply, weight};
