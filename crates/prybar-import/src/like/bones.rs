use prybar_mdl::ir::Bone;
use prybar_scene::include::bone_map;

use crate::report::ImportReport;

/// Which bone of the file is which of the other model.
pub struct Bones {
    /// By bone of the file.
    pub like: Vec<Option<usize>>,
    /// By bone of the other model.
    own: Vec<Option<usize>>,
}

impl Bones {
    pub fn new(own: &[Bone], like: &[Bone], report: &mut ImportReport) -> Self {
        let bones = Bones {
            like: bone_map(own, like),
            own: bone_map(like, own),
        };
        let gone = like.iter().zip(&bones.own).filter(|(_, own)| own.is_none());
        let gone: Vec<&str> = gone.map(|(b, _)| b.name.as_str()).collect();
        if !gone.is_empty() {
            let (count, shown) = (gone.len(), gone[..gone.len().min(5)].join(", "));
            report.warn(format!(
                "{count} bones of the --like model are not in the file ({shown}): what it \
                 attaches to them was left out"
            ));
        }
        bones
    }

    /// The file's bone for bone `i` of the other model.
    pub fn own(&self, i: i32) -> Option<i32> {
        let own = self.own.get(usize::try_from(i).ok()?).copied().flatten();
        own.and_then(|b| i32::try_from(b).ok())
    }
}
