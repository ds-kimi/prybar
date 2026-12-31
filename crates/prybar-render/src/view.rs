use std::str::FromStr;

use glam::Vec3;
use serde::Serialize;

/// Where a view is seen from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Angle {
    PosX,
    NegX,
    PosY,
    NegY,
    Top,
    Bottom,
    /// In perspective, at the options' `yaw` and `pitch`.
    Free,
    /// A view model as the player sees it, with this `ViewModelFOV`.
    Eye(u8),
}

/// One side of an exact view: which model axis runs along it and its
/// value at both ends, so any spot of the picture, at any scale, turns
/// into model units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Axis {
    /// `x`, `y` or `z`.
    pub axis: char,
    /// Value at the left edge, or the bottom one.
    pub from: f32,
    /// Value at the right edge, or the top one.
    pub to: f32,
}

/// What Half-Life 2 weapons have.
const EYE_FOV: u8 = 54;

/// Name, yaw, pitch, and the unit vectors toward the eye, to the right
/// and up. Right is where a person looking at the model would see it.
type Row = (&'static str, f32, f32, [Vec3; 3]);

const ROWS: [(Angle, Row); 6] = [
    (Angle::PosX, ("+x", 90.0, 0.0, [Vec3::X, Vec3::Y, Vec3::Z])),
    (
        Angle::NegX,
        ("-x", -90.0, 0.0, [Vec3::NEG_X, Vec3::NEG_Y, Vec3::Z]),
    ),
    (
        Angle::PosY,
        ("+y", 180.0, 0.0, [Vec3::Y, Vec3::NEG_X, Vec3::Z]),
    ),
    (
        Angle::NegY,
        ("-y", 0.0, 0.0, [Vec3::NEG_Y, Vec3::X, Vec3::Z]),
    ),
    (Angle::Top, ("top", 0.0, 90.0, [Vec3::Z, Vec3::X, Vec3::Y])),
    (
        Angle::Bottom,
        ("bottom", 0.0, -90.0, [Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y]),
    ),
];

impl Angle {
    /// `None` for [`Angle::Free`] and [`Angle::Eye`].
    pub(crate) fn exact(self) -> Option<Row> {
        ROWS.iter().find(|(a, _)| *a == self).map(|(_, r)| *r)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Eye(_) => "eye",
            _ => self.exact().map_or("3d", |r| r.0),
        }
    }
}

impl FromStr for Angle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let t = s.trim().to_ascii_lowercase();
        let t = match t.as_str() {
            "+z" => "top",
            "-z" => "bottom",
            "x" => "+x",
            "y" => "+y",
            other => other,
        };
        // `eye:62` for a weapon whose `ViewModelFOV` is 62.
        let fov = match t.strip_prefix("eye") {
            Some("") => Some(EYE_FOV),
            rest => rest.and_then(|f| f.strip_prefix(':')?.parse().ok()),
        };
        let found = ROWS.iter().find(|(_, r)| r.0 == t).map(|(a, _)| *a);
        found
            .or((t == "3d").then_some(Self::Free))
            .or(fov.filter(|f| (10..=120).contains(f)).map(Self::Eye))
            .ok_or_else(|| {
                format!(
                    "View `{s}`: use +x, -x, +y, -y, top, bottom, 3d, eye or eye:<fov 10 to 120>"
                )
            })
    }
}

/// `+X`, `-Y`...: the model axis a unit vector runs along.
pub(crate) fn signed(v: Vec3) -> &'static str {
    let names = [("+X", "-X"), ("+Y", "-Y"), ("+Z", "-Z")];
    let i = v.abs().max_position();
    let (plus, minus) = names[i.min(2)];
    if v[i.min(2)] < 0.0 {
        minus
    } else {
        plus
    }
}
