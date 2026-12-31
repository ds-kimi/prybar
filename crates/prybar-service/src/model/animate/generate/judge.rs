use super::{Generated, GeneratedClip};
use crate::model::animate::{drawn, SpecInput, PREVIEW_CELLS};
use crate::model::render::save_png;
use crate::model::{MotionOptions, RenderOptions, BACKDROP};
use crate::{Result, ServiceError};

/// Puts every clip on the model `like`, draws it, and sorts them.
pub fn judge(out: &mut Generated, like: &str, progress: &(dyn Fn(&str) + Sync)) -> Result<()> {
    let o = strip();
    for clip in &mut out.clips {
        progress(&format!("drawing seed {}", clip.seed));
        let spec = SpecInput::File(clip.spec.clone());
        let (picture, mut made) = drawn(&[spec], (like, None), &o)?;
        clip.made = made.sequences.pop();
        match picture {
            Ok(r) => clip
                .picture
                .iter()
                .try_for_each(|to| save_png(to, &r.png))?,
            // Nothing to draw, but the checks still count.
            Err(ServiceError::Invalid { .. }) => clip.picture = None,
            Err(e) => return Err(e),
        }
    }
    out.clips.sort_by_key(worse);
    Ok(())
}

/// Findings, then warnings, then the seed.
fn worse(c: &GeneratedClip) -> (Option<(usize, usize)>, u32) {
    let count = c.made.as_ref().map(|m| (m.checks.len(), m.warnings.len()));
    (count, c.seed)
}

fn strip() -> RenderOptions {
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

#[cfg(test)]
mod tests {
    use super::GeneratedClip;

    #[test]
    fn the_lower_seed_wins_a_draw() {
        let clip = |seed| GeneratedClip {
            seed,
            ..GeneratedClip::default()
        };
        let mut all = [clip(3), clip(1), clip(2)];
        all.sort_by_key(super::worse);
        assert_eq!(all.map(|c| c.seed), [1, 2, 3]);
    }
}
