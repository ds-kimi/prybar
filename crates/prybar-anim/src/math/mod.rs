//! Rigid transforms in double precision, and turns that come out the same
//! on every system: the sine of the C library differs between them.

mod rigid;
mod turn;

pub use rigid::Rigid;
pub use turn::{angle, axis_angle, slerp, turned};
