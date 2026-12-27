use prybar_mdl::ir::ModelIr;

use crate::qc::statement::Statement;

/// The most convex pieces studiomdl makes when the QC does not say.
const PIECES: usize = 40;

/// What a `$collisionmodel` lets its mesh be made of. Past that studiomdl
/// puts one hull around everything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hulls {
    /// `$concave`: more than one piece.
    pub several: bool,
    /// `$maxconvexpieces`.
    pub most: usize,
}

impl Hulls {
    pub fn of(s: &Statement) -> Self {
        let mut pairs = s.words.windows(2);
        let most = pairs.find(|w| w[0].is("$maxconvexpieces"));
        Hulls {
            several: s.words.iter().any(|w| w.is("$concave")),
            most: most.and_then(|w| w[1].text.parse().ok()).unwrap_or(PIECES),
        }
    }

    /// What to tell when the collision of `ir` has more pieces.
    pub fn lacks(self, ir: &ModelIr) -> Option<String> {
        let solids = ir.physics.iter().flat_map(|p| &p.solids);
        let pieces: usize = solids.map(|s| s.pieces.len()).sum();
        let line = match pieces {
            0 | 1 => return None,
            _ if !self.several => "$concave".into(),
            n if n > self.most => format!("$maxconvexpieces {n}"),
            _ => return None,
        };
        Some(format!(
            "the collision mesh has {pieces} pieces, and studiomdl puts one hull around them \
             all: add {line} to the $collisionmodel"
        ))
    }
}
