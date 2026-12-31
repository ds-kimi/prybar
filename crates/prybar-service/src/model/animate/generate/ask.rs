use super::name;
use crate::{Result, ServiceError};
use std::path::PathBuf;

/// What the model can make.
const SECONDS: std::ops::RangeInclusive<f64> = 0.5..=10.0;
const MOST_SEEDS: u32 = 16;
const MOST_POINTS: usize = 64;
/// Metres; the helper's numbers are small ones.
const FAR: f64 = 100.0;
/// The model reads far less; more is a mistake.
const MOST_LETTERS: usize = 1000;

#[derive(Debug, Clone, Default)]
pub struct GenerateOptions {
    pub prompt: String,
    pub seconds: f64,
    /// The first seed; the others count up from it.
    pub seed: u32,
    /// How many clips to make.
    pub seeds: u32,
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

pub fn check(o: &GenerateOptions) -> Result<()> {
    let usage = |why: String| Err(ServiceError::Usage(why));
    let letters = o.prompt.chars().count();
    if o.prompt.trim().is_empty() || letters > MOST_LETTERS || o.prompt.contains('\0') {
        return usage(format!("prompt: expected 1 to {MOST_LETTERS} letters"));
    }
    if !SECONDS.contains(&o.seconds) {
        let (least, most) = (SECONDS.start(), SECONDS.end());
        return usage(format!("seconds: expected {least} to {most}"));
    }
    if !(1..=MOST_SEEDS).contains(&o.seeds) {
        return usage(format!("seeds: expected 1 to {MOST_SEEDS}"));
    }
    if o.seed > i32::MAX as u32 - MOST_SEEDS {
        return usage("seed: too large".into());
    }
    let near = |p: &[f64; 2]| p.iter().all(|v| v.abs() <= FAR);
    if o.path.len() == 1 || o.path.len() > MOST_POINTS || !o.path.iter().all(near) {
        let why = "path: expected 2 to 64 places `left,forward`, in metres, within 100";
        return usage(why.into());
    }
    name::check(o.name.as_deref())
}
