use std::str::FromStr;

use glam::{Mat4, Vec3};
use prybar_mdl::ir::ModelIr;

use crate::marker::{self, Focus};
use crate::view::Angle;

/// The way an opening faces.
#[derive(Debug, Clone, PartialEq)]
pub enum Toward {
    /// To the viewer of an exact view.
    View(Angle),
    /// Along the forward axis of an attachment.
    Along(String),
}

impl FromStr for Toward {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        match s.parse::<Angle>() {
            Ok(Angle::Free) => Err(
                "Openings: 3d is no direction; use +x, -x, +y, -y, top, bottom or an attachment"
                    .into(),
            ),
            Ok(a) if a.exact().is_some() => Ok(Self::View(a)),
            Err(e) if s.trim().is_empty() => Err(e),
            // `eye` is no direction either, but attachments are called that.
            _ => Ok(Self::Along(s.trim().to_owned())),
        }
    }
}

/// The unit vector out of the openings looked for.
pub fn direction(ir: &ModelIr, world: &[Mat4], t: &Toward) -> Result<Vec3, String> {
    let name = match t {
        Toward::View(a) => return Ok(a.exact().map_or(Vec3::X, |r| r.3[0])),
        Toward::Along(name) => name,
    };
    let focus = Focus::Named(name.clone());
    let found = marker::resolve(ir, world, (&[], &[], Some(&focus)))
        .map_err(|e| e.replacen("focus", "openings", 1))?;
    let axes = found.0.first().and_then(|m| m.axes);
    let dir = axes.map(|a| Vec3::from(a[0]).normalize_or_zero());
    dir.filter(|d| *d != Vec3::ZERO)
        .ok_or_else(|| format!("openings: `{name}` has no direction; use an attachment or a view"))
}
