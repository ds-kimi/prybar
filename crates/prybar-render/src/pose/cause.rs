use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;

/// Why sequence `seq` could not be sampled, for the note.
pub fn cause(ir: &ModelIr, seq: usize) -> &'static str {
    match pose::animation(ir, seq) {
        _ if ir.bones.is_empty() => "the model has no bones",
        None => "it names no animation",
        Some(a) if a.frames.is_empty() => {
            "its frames were not decoded (their data may be in a missing .ani file)"
        }
        Some(_) => "a frame could not be decoded",
    }
}
