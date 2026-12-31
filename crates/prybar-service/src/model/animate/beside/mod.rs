//! A second model in the picture of a first: the rope in the hands, the
//! weapon in the fist. In the game they stay two models.

mod joined;
mod mesh;
#[cfg(test)]
mod tests;
mod textures;

use super::boned::open_with;
use super::make::add;
use super::SpecInput;
use crate::model::render::games;
use crate::texture::Sources;
use crate::{Result, ServiceError};
use joined::joined;
use prybar_mdl::ModelIr;
use textures::Both;

/// The other model, and what it does meanwhile.
#[derive(Debug, Clone, PartialEq)]
pub struct Beside {
    pub model: String,
    /// Without one its bones go with those of the same name, as the game
    /// puts a weapon in a hand, and the others stay as they are.
    pub spec: Option<SpecInput>,
}

/// It, read, with what it takes to draw it.
pub struct Other {
    ir: ModelIr,
    sequence: Option<usize>,
    sources: Sources,
    /// The first of its materials in the joined model.
    first: usize,
    /// What is likely not meant in its spec.
    pub problems: Vec<String>,
}

impl Other {
    pub fn open(b: &Beside) -> Result<Self> {
        let (mut ir, _) = open_with(&b.model, None)?;
        let mut problems = Vec::new();
        let mut sequence = None;
        if let Some(spec) = &b.spec {
            let made = add(&mut ir, (&b.model, 0), std::slice::from_ref(spec))?;
            problems = super::made::problems(&made);
            let name = made.last().map_or("", |m| m.name.as_str());
            sequence = ir.sequences.iter().position(|s| s.name == name);
        }
        Ok(Self {
            sources: Sources::for_model(&b.model, &games()),
            ir,
            sequence,
            first: 0,
            problems,
        })
    }

    /// Puts it into `ir`, moving through sequence `seq` of that.
    pub fn join(&mut self, ir: &mut ModelIr, seq: usize) -> Result<()> {
        self.first = ir.materials.len();
        joined(ir, seq, (&self.ir, self.sequence)).map_err(ServiceError::Usage)
    }

    /// Textures of the joined model; `main` has those of the first.
    pub fn textures<'a>(&'a self, main: &'a Sources) -> Both<'a> {
        Both::new(main, (&self.sources, &self.ir, self.first))
    }
}
