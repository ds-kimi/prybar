use super::{name, Provider};
use crate::{Result, ServiceError};
use std::path::PathBuf;

const MOST_SEEDS: u32 = 16;
const MOST_POINTS: usize = 64;
/// Metres; the helper's numbers are small ones.
const FAR: f64 = 100.0;
#[derive(Debug, Clone, Default)]
pub struct GenerateOptions {
    pub prompt: String,
    /// The provider's usual length when not given.
    pub seconds: Option<f64>,
    /// The first seed; the others count up from it. Services have none: there
    /// it only numbers the files.
    pub seed: u32,
    /// How many clips to make: 4 when that is quick, else 1.
    pub seeds: Option<u32>,
    pub provider: Provider,
    /// The user agreed that the prompt is sent, and to the price. Only looked
    /// at for services.
    pub yes: bool,
    /// Places to pass, metres to the left and forward.
    pub path: Vec<[f64; 2]>,
    /// The files go here.
    pub out: PathBuf,
    /// The model to put them on.
    pub like: Option<String>,
    /// What the sequence and the files are called; from the prompt when not
    /// given.
    pub name: Option<String>,
    /// Replace files of the same names.
    pub overwrite: bool,
}

/// The length and the number of clips, once everything asked for is fine.
pub fn check(o: &GenerateOptions) -> Result<(f64, u32)> {
    let usage = |why: String| Err(ServiceError::Usage(why));
    let f = o.provider.facts();
    let seconds = o.seconds.unwrap_or(f.usual);
    let seeds = o.seeds.unwrap_or(f.clips);
    let letters = o.prompt.chars().count();
    if o.prompt.trim().is_empty() || letters > f.letters || o.prompt.contains('\0') {
        return usage(format!("prompt: expected 1 to {} letters", f.letters));
    }
    if !(f.least..=f.most).contains(&seconds) || f.step.is_some_and(|s| seconds % s != 0.0) {
        let (least, most, step) = (f.least, f.most, f.step);
        let steps = step.map_or(String::new(), |s| format!(" in steps of {s}"));
        return usage(format!("seconds: expected {least} to {most}{steps}"));
    }
    if !(1..=MOST_SEEDS).contains(&seeds) {
        return usage(format!("seeds: expected 1 to {MOST_SEEDS}"));
    }
    if o.seed > i32::MAX as u32 - MOST_SEEDS {
        return usage("seed: too large".into());
    }
    path(o)?;
    name::check(o.name.as_deref())?;
    Ok((seconds, seeds))
}

fn path(o: &GenerateOptions) -> Result<()> {
    let near = |p: &[f64; 2]| p.iter().all(|v| v.abs() <= FAR);
    let why = match o.path.len() {
        0 => return Ok(()),
        _ if o.provider != Provider::Local => "only the local model follows one",
        2..=MOST_POINTS if o.path.iter().all(near) => return Ok(()),
        _ => "expected 2 to 64 places `left,forward`, in metres, within 100",
    };
    Err(ServiceError::Usage(format!("path: {why}")))
}
