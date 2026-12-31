use crate::model::include::merge;
use crate::model::render::games;
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_anim::{Baked, Error, Spec, MAX_BYTES};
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

/// The frames of `spec` on `ir`, the model `like`. A base it lacks is
/// looked for in its `$includemodel` files, which stay where they are:
/// only the frames come from there.
pub fn frames(ir: &ModelIr, like: &str, spec: &Spec) -> std::result::Result<Baked, Error> {
    let base = spec.base.as_ref().map(|b| b.sequence.as_str());
    let has = |name: &str| {
        ir.sequences
            .iter()
            .any(|s| s.name.eq_ignore_ascii_case(name))
    };
    if base.is_none_or(has) || ir.include_models.is_empty() {
        return prybar_anim::bake(ir, spec);
    }
    let mut all = ir.clone();
    let found = merge(&mut all, &Sources::for_model(like, &games()));
    prybar_anim::bake(&all, spec).map_err(|e| match (e, found.notes.first()) {
        (Error::Spec { at, problem }, Some(note)) if at == "base.sequence" => Error::Spec {
            at,
            problem: format!("{problem} ({note})"),
        },
        (e, _) => e,
    })
}
