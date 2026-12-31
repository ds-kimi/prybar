use super::boned::{count, open_with};
use super::shared::Shared;
use super::SpecInput;
use crate::model::open;
use crate::model::render::pick;
use crate::{Result, ServiceError};
use prybar_anim::beats::{self, Beats};
use prybar_anim::check::{check, Finding};
use prybar_anim::{Clip, Known};
use prybar_mdl::ModelIr;
use serde::Serialize;

/// A sequence as a table.
#[derive(Debug, Clone, Serialize)]
pub struct Told {
    #[serde(flatten)]
    pub beats: Beats,
    /// `$includemodel` files that were not found.
    pub notes: Vec<String>,
}

/// What the checks say of the sequences of a model.
#[derive(Debug, Clone, Serialize)]
pub struct Checked {
    /// How many were looked at.
    pub checked: usize,
    /// Layers and those without frames, which are no poses to look at.
    pub skipped: Vec<String>,
    /// Only those with findings.
    pub sequences: Vec<Found>,
    /// `$includemodel` files that were not found.
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub sequence: String,
    pub checks: Vec<Finding>,
}

/// Reads sequence `name` of the model `arg` back as a table; with `specs`
/// what the last of them makes of the model instead.
pub fn beats(
    (arg, bones): (&str, Option<&SpecInput>),
    name: Option<&str>,
    specs: &[SpecInput],
) -> Result<Told> {
    let (mut ir, bones) = open_with(arg, bones)?;
    let mut shared = Shared::new(&ir, (arg, count(&bones)));
    // What leads a loose group is told by the model's own sequences: a new
    // one, counted among them, could make the magazine lead the gun.
    let own = shared.whole(&ir);
    let known = Known::new(&own);
    let mut name = name.unwrap_or("0").to_owned();
    for input in specs {
        let made = shared.add(&mut ir, &input.read()?);
        let (_, done) = made.map_err(|e| ServiceError::invalid(input.label(), e))?;
        name = done.name;
    }
    if specs.is_empty() {
        ir = shared.whole(&ir);
    }
    let seq = pick::sequence(&ir, Some(&name))?.unwrap_or(0);
    let clip = clip(&ir, seq)?;
    let info = &prybar_anim::rig::describe(&ir, None).sequences[seq];
    Ok(Told {
        beats: beats::beats(&known, &clip, &info.name, &info.events),
        notes: shared.notes,
    })
}

/// Checks sequence `name` of the model `arg`, or every one.
pub fn checked(arg: &str, name: Option<&str>) -> Result<Checked> {
    let ir = open(arg)?;
    let shared = Shared::new(&ir, (arg, 0));
    let ir = shared.whole(&ir);
    let one = pick::sequence(&ir, name)?;
    let known = Known::new(&ir);
    let mut out = Checked {
        checked: 0,
        skipped: Vec::new(),
        sequences: Vec::new(),
        notes: shared.notes,
    };
    for i in one.map_or(0..ir.sequences.len(), |i| i..i + 1) {
        let sequence = ir.sequences[i].name.clone();
        match clip(&ir, i) {
            Ok(clip) => {
                out.checked += 1;
                let checks = check(&known, &clip, Some(i));
                if !checks.is_empty() {
                    out.sequences.push(Found { sequence, checks });
                }
            }
            Err(e) if one.is_some() => return Err(e),
            Err(_) => out.skipped.push(sequence),
        }
    }
    Ok(out)
}

fn clip(ir: &ModelIr, seq: usize) -> Result<Clip> {
    let name = &ir.sequences.get(seq).map_or("", |s| s.name.as_str());
    let most = prybar_anim::MAX_BONES;
    let why = match ir.bones.len() > most {
        true => format!("the model has more than {most} bones"),
        false => format!("sequence `{name}` is a layer or has no frames"),
    };
    Clip::of(ir, seq).ok_or(ServiceError::Usage(why))
}
