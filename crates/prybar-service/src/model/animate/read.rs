use crate::model::include::merge;
use crate::model::render::games;
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_anim::{Baked, Delivered, Error, Spec, MAX_BYTES};
use prybar_mdl::ModelIr;
use std::io::Read;
use std::path::Path;

/// The spec at `path`, read no further than one may be long.
pub fn spec(path: &Path) -> Result<Spec> {
    let fail = |e: std::io::Error| match e.kind() {
        std::io::ErrorKind::NotFound => ServiceError::NotFound(path.display().to_string()),
        _ => ServiceError::io(path, e),
    };
    let file = std::fs::File::open(path).map_err(fail)?;
    let mut json = Vec::new();
    let mut some = file.take(MAX_BYTES as u64 + 1);
    some.read_to_end(&mut json).map_err(fail)?;
    Spec::parse(&json).map_err(|e| ServiceError::invalid(path.display(), e))
}

/// The model `like` with the sequences of its `$includemodel` files, when
/// a spec names one `ir` lacks: only frames and events come from there.
pub struct Shared {
    /// The model as it was then, with these.
    pub all: Option<ModelIr>,
    notes: Vec<String>,
}

impl Shared {
    pub fn new(ir: &ModelIr, like: &str, specs: &[Spec]) -> Self {
        let has = |name: &str| {
            ir.sequences
                .iter()
                .any(|s| s.name.eq_ignore_ascii_case(name))
        };
        let bases = specs.iter().filter_map(|s| s.base.as_ref());
        let mut names = bases
            .map(|b| &b.sequence)
            .chain(specs.iter().map(|s| &s.name));
        if ir.include_models.is_empty() || names.all(|n| has(n)) {
            return Shared {
                all: None,
                notes: Vec::new(),
            };
        }
        let mut all = ir.clone();
        let notes = merge(&mut all, &Sources::for_model(like, &games())).notes;
        Shared {
            all: Some(all),
            notes,
        }
    }

    /// Bakes `spec` and adds it to `ir`. A base may also be a sequence an
    /// earlier spec added.
    pub fn add(
        &self,
        ir: &mut ModelIr,
        spec: &Spec,
    ) -> std::result::Result<(Baked, Delivered), Error> {
        let base = spec.base.as_ref().map(|b| b.sequence.as_str());
        let own = |n: &str| ir.sequences.iter().any(|s| s.name.eq_ignore_ascii_case(n));
        let from = self.all.as_ref().filter(|_| !base.is_none_or(own));
        let baked = prybar_anim::bake(from.unwrap_or(ir), spec).map_err(|e| self.why(e))?;
        let done = prybar_anim::deliver((ir, self.all.as_ref()), spec, &baked)?;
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
