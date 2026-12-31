//! What a spec and a model may ask for. All checked before anything is
//! allocated for it.

pub const MAX_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_SECONDS: f64 = 60.0;
pub const MAX_FPS: f64 = 120.0;
pub const MAX_BONES: usize = 128;
pub const MAX_KEYS: usize = 1000;
pub const MAX_FOLLOWS: usize = 256;
pub const MAX_REACHES: usize = 1000;
pub const MAX_HANDS: usize = 256;
pub const MAX_CHAINS: usize = 64;
/// Bones of one chain, and what holds them.
pub const MAX_CHAIN: usize = 64;
pub const MAX_PINS: usize = 64;
/// Places one move goes through.
pub const MAX_THROUGH: usize = 64;
pub const MAX_EVENTS: usize = 256;
/// Joints of a BVH file.
pub const MAX_JOINTS: usize = 512;
/// Short names for bones.
pub const MAX_NAMES: usize = 256;
/// The viewport, the renderer and the exports read no more of a sequence.
pub const MAX_FRAMES: usize = prybar_scene::pose::MAX_FRAMES;
/// What a sequence can count its animations with.
pub const MAX_ANIMATIONS: usize = i16::MAX as usize;
/// Longer names are refused, which also bounds the search for a near one.
pub const MAX_NAME: usize = 128;
/// Any single number, in units or degrees. Far past a Source map.
pub const MAX_NUMBER: f64 = 100_000.0;
