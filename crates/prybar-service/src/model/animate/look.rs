use super::read::{spec, Shared};
use crate::model::render::{games, pick};
use crate::model::{include, open};
use crate::texture::Sources;
use crate::{Result, ServiceError};
use prybar_anim::beats::{self, Beats};
use prybar_anim::check::{check, Finding};
use prybar_anim::{Clip, Known};
use prybar_mdl::ModelIr;
use serde::Serialize;
use std::path::Path;

/// What the checks say of one sequence of a model.
#[derive(Debug, Clone, Serialize)]
pub struct Checked {
    pub sequence: String,
    pub findings: Vec<Finding>,
}

/// Reads sequence `name` of the model `arg` back as a table; with a `spec`
/// what that makes of the model instead.
pub fn beats(arg: &str, (name, path): (Option<&str>, Option<&Path>)) -> Result<Beats> {
    let mut ir = merged(arg)?;
    let name = match path {
        Some(path) => {
            let spec = spec(path)?;
            let shared = Shared::new(&ir, arg, std::slice::from_ref(&spec));
            let made = shared.add(&mut ir, &spec);
            made.map_err(|e| ServiceError::invalid(path.display(), e))?
                .1
                .name
        }
        None => name.unwrap_or("0").to_owned(),
    };
    let seq = pick::sequence(&ir, Some(&name))?.unwrap_or(0);
    let known = Known::new(&ir);
    let info = &known.rig.sequences[seq];
    let none = || {
        ServiceError::Usage(format!(
            "sequence `{}` is a layer or has no frames",
            info.name
        ))
    };
    let clip = Clip::of(&ir, seq).ok_or_else(none)?;
    Ok(beats::beats(&known, &clip, &info.name, &info.events))
}

/// Checks sequence `name` of the model `arg`, or every one; those with
/// nothing to say are left out then.
pub fn checked(arg: &str, name: Option<&str>) -> Result<Vec<Checked>> {
    let ir = merged(arg)?;
    let one = pick::sequence(&ir, name)?;
    let known = Known::new(&ir);
    let all = one.map_or(0..ir.sequences.len(), |i| i..i + 1);
    let look = |i: usize| {
        let findings = check(&known, &Clip::of(&ir, i)?, Some(i));
        let sequence = ir.sequences[i].name.clone();
        (one.is_some() || !findings.is_empty()).then_some(Checked { sequence, findings })
    };
    Ok(all.filter_map(look).collect())
}

fn merged(arg: &str) -> Result<ModelIr> {
    let mut ir = open(arg)?;
    if !ir.include_models.is_empty() {
        include::merge(&mut ir, &Sources::for_model(arg, &games()));
    }
    Ok(ir)
}
