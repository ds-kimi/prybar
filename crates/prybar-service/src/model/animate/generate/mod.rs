//! Clips from a text prompt, made on this machine or by a service, put on
//! a model and compared by the checks.

mod ask;
mod draw;
mod judge;
mod name;
mod provider;
mod report;
mod setup;
mod write;

pub use ask::GenerateOptions;
pub use provider::Provider;
pub use report::{Generated, GeneratedClip};
pub use setup::{motion_ready, motion_setup, MotionSetup};

use crate::model::{failure, open};
use crate::{Result, ServiceError};
use prybar_anim::takes_motion;
use prybar_tools::motion;

/// Makes clips of one prompt. With `o.like` each is put on that model,
/// checked and drawn, and the one with the fewest findings is first.
/// Nothing is sent to a service without `o.yes`.
pub fn generate(o: &GenerateOptions, progress: &(dyn Fn(&str) + Sync)) -> Result<Generated> {
    let size = ask::check(o)?;
    provider::agreed(o, size)?;
    let maker = o.provider.open()?;
    // Before the work, not after: a mistyped model or folder.
    if let Some(like) = &o.like {
        takes_motion(&open(like)?).map_err(|e| ServiceError::invalid(like, e))?;
    }
    let mut out = Generated::new(o, size);
    write::free(o, &out)?;
    let asked = std::mem::take(&mut out.clips);
    for clip in asked {
        progress(&format!("making seed {}", clip.seed));
        // What stops one, such as a broken helper or no credit, stops the
        // next too: keep what there is.
        if let Err(e) = one(o, &*maker, &clip, &mut out, progress) {
            out.failures
                .push(failure(&format!("seed {}", clip.seed), &e));
            break;
        }
        out.clips.push(clip);
    }
    if let Some(like) = &o.like {
        judge::judge(&mut out, like, progress);
    }
    Ok(out)
}

fn one(
    o: &GenerateOptions,
    maker: &dyn motion::Provider,
    clip: &GeneratedClip,
    out: &mut Generated,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<()> {
    let ask = motion::Ask {
        prompt: &o.prompt,
        seconds: out.seconds,
        seed: clip.seed,
        path: &o.path,
    };
    let by = (o.provider, maker);
    let (made, slip) = provider::order(by, &ask, clip, progress)?;
    let wrote = write::write(clip, &out.name, &made.bvh);
    // It is on the disk, if only as one that cannot be read.
    if !matches!(wrote, Err(ServiceError::Io { .. })) {
        slip.close();
    }
    wrote?;
    out.model = made.model;
    out.unknown_words = made.unknown_words;
    Ok(())
}
