//! What goes along with new bones: boxes, attachments, the collision.

mod attach;
mod extent;
mod ragdoll;
mod solid;
mod turn;

pub use attach::attachments;
pub use extent::{hitboxes, of, Extent};
pub use solid::split;
pub use turn::{to_bone, unturned};
