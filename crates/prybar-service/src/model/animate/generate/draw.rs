use super::GeneratedClip;
use crate::model::animate::{drawn, SpecInput, PREVIEW_CELLS};
use crate::model::render::save_png;
use crate::model::{MotionOptions, RenderOptions, BACKDROP};
use crate::{Result, ServiceError};

/// Puts a clip on the model `like`, checks and draws it.
pub fn draw(clip: &mut GeneratedClip, like: &str, o: &RenderOptions) -> Result<()> {
    let spec = SpecInput::File(clip.spec.clone());
    let (picture, mut made) = drawn(&[spec], (like, None), (o, None))?;
    clip.made = made.sequences.pop();
    match picture {
        Ok(r) => clip.picture.iter().try_for_each(|to| save_png(to, &r.png)),
        // Nothing to draw, but the checks still count.
        Err(ServiceError::Invalid { .. }) => {
            clip.picture = None;
            Ok(())
        }
        Err(e) => Err(e),
    }
}

pub fn strip() -> RenderOptions {
    let motion = MotionOptions {
        strip: Some(PREVIEW_CELLS),
        ..MotionOptions::default()
    };
    RenderOptions {
        size: motion.size(),
        background: Some(BACKDROP),
        motion,
        ..RenderOptions::default()
    }
}
