use std::str::FromStr;

use super::{Focus, Mark};
use crate::view::Angle;

/// `x,y,z`, each a finite number no model goes past.
pub fn point(s: &str) -> Option<[f32; 3]> {
    let mut parts = s.split(',').map(|c| c.trim().parse::<f32>().ok());
    let v = [parts.next()??, parts.next()??, parts.next()??];
    let ok = parts.next().is_none() && v.iter().all(|c| c.is_finite() && c.abs() < 1e7);
    ok.then_some(v)
}

fn direction(s: &str) -> Result<Angle, String> {
    let a: Angle = s.parse()?;
    match a.exact() {
        None => Err("Point: aim it at +x, -x, +y, -y, top or bottom".into()),
        Some(_) => Ok(a),
    }
}

impl FromStr for Mark {
    type Err = String;

    /// `[name=]x,y,z[:aim][@bone]`; without a name the numbers are the name.
    fn from_str(s: &str) -> Result<Self, String> {
        let (name, rest) = s.rsplit_once('=').unwrap_or(("", s));
        let (at, bone) = match rest.split_once('@') {
            Some((at, b)) => (at, Some(b.trim().to_owned())),
            None => (rest, None),
        };
        let (at, aim) = match at.split_once(':') {
            Some((at, a)) => (at, Some(direction(a)?)),
            None => (at, None),
        };
        let position = point(at).ok_or_else(|| {
            format!("Point `{s}`: expected `name=x,y,z` in model units, or `name=x,y,z:+x@bone` to aim it and name its bone")
        })?;
        let name = match name.trim() {
            "" => at.trim(),
            n => n,
        };
        Ok(Self {
            name: name.to_owned(),
            position,
            bone,
            aim,
        })
    }
}

impl FromStr for Focus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match (s.trim(), point(s)) {
            ("", _) => Err("Focus: give a name or x,y,z".into()),
            (_, Some(p)) => Ok(Self::Point(p)),
            (name, None) => Ok(Self::Named(name.to_owned())),
        }
    }
}
