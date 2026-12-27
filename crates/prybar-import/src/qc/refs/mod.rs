//! Which files a QC names, and for what.

mod body;
mod header;
mod hulls;
mod motion;
mod plays;
mod rates;
mod shapes;
mod turned;

pub use header::header;
pub use hulls::Hulls;
pub use rates::rates;
pub use turned::turned;

use std::collections::BTreeMap;

use super::path::{inside, with_ending};
use super::statement::Statement;
use super::token::Token;

/// Flex names by frame of a VTA.
pub type Frames = BTreeMap<usize, Vec<String>>;

/// What a named file holds.
#[derive(Debug, Clone, PartialEq)]
pub enum What {
    /// Choice `choice` of `choices` of body part `part`.
    Body {
        part: String,
        choice: usize,
        choices: usize,
    },
    /// LOD `level` of the reference whose file has the stem `of`.
    Lod { of: String, level: usize },
    /// The shapes of the reference `of`: flex names by frame. `lids` when
    /// eyelids use the file too.
    Shapes {
        of: String,
        frames: Frames,
        lids: bool,
    },
    /// An animation, by the sequences that play it, best first. `layer`
    /// when the QC makes it a delta one, `made` when it changes the file
    /// in another way.
    Motion {
        of: Vec<String>,
        layer: bool,
        made: bool,
    },
    /// The one mesh of `$collisionmodel`.
    Collision(Hulls),
    /// A ragdoll's collision.
    Joints,
    /// Something the import never has.
    Other,
}

/// A file the QC names.
#[derive(Debug, Clone, PartialEq)]
pub struct Ref {
    pub what: What,
    /// As the QC spells it.
    pub said: String,
    /// From the folder of the QC; `None` when it lies outside.
    pub path: Option<String>,
    /// How much larger studiomdl makes it.
    pub scale: f32,
    /// [`Token::at`].
    pub at: String,
}

impl Ref {
    /// `word` of `from`, whose file ends in `ending` when it says none.
    fn new(what: What, (from, word): (&Statement, &Token), ending: &str) -> Self {
        let path = inside(&from.folder, &word.text);
        Ref {
            what,
            said: word.text.clone(),
            path: path.map(|p| with_ending(p, ending)),
            scale: from.scale,
            at: word.at(),
        }
    }

    pub fn is_body(&self) -> bool {
        matches!(self.what, What::Body { .. })
    }
}

/// Every file `all` names, in their order.
pub fn all(all: &[Statement]) -> Vec<Ref> {
    let mut out = body::refs(all);
    out.extend(motion::refs(all));
    for s in all {
        let what = match s.command.as_str() {
            "$collisionmodel" => What::Collision(Hulls::of(s)),
            "$collisionjoints" => What::Joints,
            "$proceduralbones" | "$collisiontext" => What::Other,
            _ => continue,
        };
        let ending = if what == What::Other { "vrd" } else { "smd" };
        out.extend(s.words.first().map(|w| Ref::new(what, (s, w), ending)));
    }
    out
}
