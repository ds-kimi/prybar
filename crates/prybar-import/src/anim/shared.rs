use prybar_mdl::ir::{Bone, ModelIr, Pose};
use prybar_scene::{include::bone_map, pose};

use super::{bind, clip, Rig};
use crate::like;
use crate::limits::MAX_POSES;
use crate::read::{Animation, Doc};
use crate::report::{some, ImportReport};
use crate::Options;

const LEFT: &str = "come from the models named by $includemodel and were left there";

/// The sequences of the other model's `$includemodel` files.
pub struct Shared<'a> {
    /// The other model with them after its own `first` ones.
    all: &'a ModelIr,
    first: usize,
    /// Whether the names must tell them, as the file has no record.
    pub lost: bool,
    /// The other model's bone for each of the file's, and the file's rest.
    bones: Vec<Option<usize>>,
    rest: Vec<Pose>,
}

impl<'a> Shared<'a> {
    pub fn new(opts: &'a Options, own: &[Bone], lost: bool) -> Option<Self> {
        let (all, like) = (opts.shared.as_deref()?, opts.like.as_deref()?);
        Some(Shared {
            all,
            first: like.sequences.len(),
            lost,
            bones: bone_map(own, &all.bones),
            rest: bind(own),
        })
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        let mut all = self.all.sequences.iter().skip(self.first);
        let at = all.position(|s| s.name.eq_ignore_ascii_case(name))?;
        Some(self.first + at)
    }

    /// Whether `anim` moves otherwise than the shared one called `name`.
    fn edited(
        &self,
        (doc, (name, anim)): (&Doc, &(&str, &Animation)),
        rig: &mut Rig<'_>,
        room: &mut usize,
    ) -> bool {
        let Some(i) = self.find(name) else {
            return false;
        };
        let rate = pose::animation(self.all, i).map(pose::rate);
        // What is wrong with one that stays out does not matter.
        let mut quiet = ImportReport::default();
        let clip = clip::one((doc, anim), (rig, room), rate, &mut quiet);
        let same = |c| like::same(&c, (self.all, i), (&self.bones, &self.rest));
        clip.is_ok_and(|c| c.is_some_and(|c| !same(c)))
    }
}

/// Says that the animations `left` stay where they are, and which of them
/// were edited: nothing else would say that the edit is gone.
pub fn tell(
    (doc, left): (&Doc, &[(&str, &Animation)]),
    shared: Option<&Shared<'_>>,
    rig: &mut Rig<'_>,
    report: &mut ImportReport,
) {
    if left.is_empty() {
        return;
    }
    report
        .notes
        .push(format!("{} animations {LEFT}", left.len()));
    let Some(shared) = shared else { return };
    let mut room = MAX_POSES;
    let mut edited = |l: &&(&str, &Animation)| shared.edited((doc, l), rig, &mut room);
    let edited: Vec<&str> = left.iter().filter(|l| edited(l)).map(|l| l.0).collect();
    if !edited.is_empty() {
        report.warn(format!(
            "{} animations differ from those of the same name in the $includemodel files, which \
             play instead ({}). Give yours a new name to have them in the model. If you changed \
             none, check the scene's frame rate in Blender",
            edited.len(),
            some(&edited)
        ));
    }
}
