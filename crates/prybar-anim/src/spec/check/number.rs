use crate::{Error, MAX_NAME, MAX_NUMBER};

pub fn within(at: &str, n: f64, min: f64, max: f64) -> Result<(), Error> {
    // Not `n < min || n > max`: NaN is neither.
    if (min..=max).contains(&n) {
        return Ok(());
    }
    let min = (min * 1e4).round() / 1e4;
    Err(Error::spec(at, format!("{n} is not from {min} to {max}")))
}

pub fn name(at: &str, name: &str) -> Result<(), Error> {
    if name.is_empty() {
        return Err(Error::spec(at, "is empty"));
    }
    if name.len() > MAX_NAME {
        return Err(Error::spec(at, format!("is over {MAX_NAME} bytes long")));
    }
    Ok(())
}

pub fn vector(at: &str, v: [f64; 3]) -> Result<(), Error> {
    v.iter()
        .try_for_each(|&n| within(at, n, -MAX_NUMBER, MAX_NUMBER))
}

/// A time of the animation. The end is checked when its length is known.
pub fn time(at: &str, t: f64) -> Result<(), Error> {
    within(at, t, 0.0, crate::MAX_SECONDS)
}
