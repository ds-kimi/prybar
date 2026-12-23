use prybar_gltf::convention::Record;
use prybar_mdl::ir::ModelIr;

use super::{center, defaults, finish, levels};
use crate::anim::{self, Clip, Rig, Shared};
use crate::attach::{self, Found};
use crate::flex;
use crate::like::{self, Bones};
use crate::physics::Triangle;
use crate::read::Doc;
use crate::report::ImportReport;
use crate::{Error, Options, Origin};

/// What the file holds besides meshes, before the other model is asked.
pub struct Moving {
    pub clips: Vec<Clip>,
    pub attachments: Vec<Found>,
    /// Of the collision, and whether they follow several bones.
    pub pieces: (Vec<Vec<Triangle>>, bool),
}

/// The animations of the file that are the model's own.
pub fn clips(
    (doc, record, origin): (&Doc, Option<&Record>, Origin),
    rig: Rig<'_>,
    opts: &Options,
    report: &mut ImportReport,
) -> Result<Vec<Clip>, Error> {
    let shared = Shared::new(opts, &rig.skeleton.bones, origin == Origin::Named);
    anim::all((doc, record, shared.as_ref()), rig, &rates(opts), report)
}

/// The rate of an animation the export did not record.
fn rates(opts: &Options) -> impl Fn(&str) -> Option<f32> + '_ {
    |name| {
        let like = opts.like.as_ref().and_then(|l| like::rate(l, name));
        let named = || opts.rates.get(&name.to_lowercase()).copied();
        like.or_else(named).or(opts.fps)
    }
}

/// Puts `moving` into the model, over what [`Options::like`] has. Gives
/// whether it had to make up a sequence.
pub fn merge(
    ir: &mut ModelIr,
    mut moving: Moving,
    (record, opts): (Option<&Record>, &Options),
    report: &mut ImportReport,
) -> Result<bool, Error> {
    defaults::collision(ir, moving.pieces, (record, opts.like.is_some()), report);
    if let Some(like) = &opts.like {
        let bones = Bones::new(&ir.bones, &like.bones, report);
        like::size(&ir.bones, &like.bones, &bones, report);
        like::header(ir, like, record);
        like::lods(ir, like, report);
        let hung = like::attachments(&mut moving.attachments, &ir.bones, like, &bones);
        ir.attachments = attach::settle(moving.attachments, report);
        let chains = like::rig(ir, like, &bones, &hung);
        like::face(ir, like, &bones, report)?;
        like::physics(ir, like, &bones, report);
        like::motion(ir, &moving.clips, like, (&bones, &chains), report)?;
    } else {
        ir.attachments = attach::settle(moving.attachments, report);
        defaults::sequences(ir, &moving.clips, report)?;
        center::center(ir, record);
    }
    let known = opts.like.as_ref().map_or(0, |l| l.flex_descs.len());
    flex::numbered(&flex::settle(ir, known), report);
    finish::finish(ir, known, report);
    defaults::moving(ir, report);
    levels::pad(ir);
    Ok(defaults::idle(ir))
}
