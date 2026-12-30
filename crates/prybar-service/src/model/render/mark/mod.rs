//! Views, points and kinds of positions as people and agents write them.

mod line;

pub use line::qc;

use crate::{Result, ServiceError};
use prybar_render::{Angle, Kind};
use std::str::FromStr;

/// One argument in the renderer's own notation; its message says what
/// it should have been.
pub fn parse<T: FromStr<Err = String>>(s: &str) -> Result<T> {
    s.parse().map_err(ServiceError::Usage)
}

pub fn list<T: FromStr<Err = String>>(all: &[String]) -> Result<Vec<T>> {
    all.iter().map(|s| parse(s)).collect()
}

/// Views by name; `quad` and `all` stand for several.
pub fn views(names: &[String]) -> Result<Vec<Angle>> {
    let mut out = Vec::new();
    for n in names {
        match n.trim().to_ascii_lowercase().as_str() {
            "quad" => out.extend([Angle::PosX, Angle::NegY, Angle::Top, Angle::Free]),
            "all" => out.extend([
                Angle::PosX,
                Angle::NegX,
                Angle::PosY,
                Angle::NegY,
                Angle::Top,
                Angle::Bottom,
            ]),
            one => out.push(parse(one)?),
        }
    }
    Ok(out)
}

/// Kinds of positions by name; `all` stands for every one.
pub fn kinds(names: &[String]) -> Result<Vec<Kind>> {
    let mut out = Vec::new();
    for n in names {
        match n.trim().eq_ignore_ascii_case("all") {
            true => out.extend(Kind::ALL),
            false => out.push(parse(n)?),
        }
    }
    Ok(out)
}
