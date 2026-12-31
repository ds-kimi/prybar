#[cfg(test)]
mod tests;

use crate::model::include::merge;
use crate::model::render::games;
use crate::texture::Sources;
use prybar_anim::{Baked, Delivered, Error, Spec};
use prybar_mdl::ModelIr;

/// The model `like` with the sequences of its `$includemodel` files: only
/// frames, events and what the checks compare with come from there.
pub struct Shared {
    /// The model as it was then, with these.
    all: Option<ModelIr>,
    pub notes: Vec<String>,
}

impl Shared {
    /// The last `added` bones of `ir` are new: no file knows them, so there
    /// they count as much as the bone they hang on.
    pub fn new(ir: &ModelIr, (like, added): (&str, usize)) -> Self {
        if ir.include_models.is_empty() {
            return Shared {
                all: None,
                notes: Vec::new(),
            };
        }
        let mut all = ir.clone();
        let notes = merge(&mut all, &Sources::for_model(like, &games())).notes;
        super::boned::hang(&mut all, added);
        Shared {
            all: Some(all),
            notes,
        }
    }

    /// `ir` with them, a copy.
    pub fn whole(&self, ir: &ModelIr) -> ModelIr {
        self.all.as_ref().unwrap_or(ir).clone()
    }

    /// Bakes `spec` and adds it to `ir`. A base may also be a sequence an
    /// earlier spec added, and so may what a hand is shaped like.
    pub fn add(&mut self, ir: &mut ModelIr, spec: &Spec) -> Result<(Baked, Delivered), Error> {
        let base = spec.base.as_ref().map(|b| b.sequence.as_str());
        let own = |n: &str| ir.sequences.iter().any(|s| s.name.eq_ignore_ascii_case(n));
        let from = self.all.as_ref().filter(|_| !base.is_none_or(own));
        let baked = prybar_anim::bake(from.unwrap_or(ir), spec).map_err(|e| self.why(e))?;
        let done = prybar_anim::deliver((ir, self.all.as_ref()), spec, &baked)?;
        if let Some(all) = &mut self.all {
            prybar_anim::deliver((all, None), spec, &baked)?;
        }
        Ok((baked, done))
    }

    /// A base may be missing because its file is.
    fn why(&self, e: Error) -> Error {
        match (e, self.notes.first()) {
            (Error::Spec { at, problem }, Some(note)) if at == "base.sequence" => Error::Spec {
                at,
                problem: format!("{problem} ({note})"),
            },
            (e, _) => e,
        }
    }
}
