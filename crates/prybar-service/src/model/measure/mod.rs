//! Positions of one model as numbers: attachments, bones, any point,
//! what is at a spot of an exact view, round openings.

use super::render::{failure, games, mark, pick, seq};
use crate::model::open;
use crate::texture::Sources;
use crate::Result;
use prybar_render::{Measure, Measured};

/// Every list takes the notation `render` uses.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeasureOptions {
    /// Kinds of positions to list; attachments and origin when nothing
    /// at all is asked for.
    pub show: Vec<String>,
    /// `[name=]x,y,z[@bone]`.
    pub points: Vec<String>,
    /// `<view>:<across>,<up>`.
    pub probes: Vec<String>,
    /// The way openings to look for face: a view or an attachment.
    pub openings: Option<String>,
    /// List the openings closest to this first.
    pub focus: Option<String>,
    pub bodygroups: Vec<String>,
    pub lod: usize,
    pub sequence: Option<String>,
    pub frame: f32,
    pub no_includes: bool,
}

/// Measures `arg` (a `.mdl` path or `<package>:<inner path>`). A name
/// the model lacks is an error that lists the ones it has.
pub fn measure(arg: &str, o: &MeasureOptions) -> Result<Measured> {
    let mut ir = open(arg)?;
    let sources = Sources::for_model(arg, &games());
    let asked = (o.sequence.as_deref(), o.no_includes);
    let (sequence, notes) = seq::resolve(&mut ir, asked, &sources)?;
    let nothing = [&o.show, &o.points, &o.probes].iter().all(|v| v.is_empty());
    let usual = ["attachments", "origin"].map(str::to_owned);
    let show = match nothing && o.openings.is_none() {
        true => &usual[..],
        false => &o.show,
    };
    let m = Measure {
        pick: pick::pick(&ir, &o.bodygroups, 0, o.lod)?,
        sequence,
        frame: o.frame,
        show: mark::kinds(show)?,
        points: mark::list(&o.points)?,
        probes: mark::list(&o.probes)?,
        openings: o.openings.as_deref().map(mark::parse).transpose()?,
        focus: o.focus.as_deref().map(mark::parse).transpose()?,
    };
    let mut r = prybar_render::measure(&ir, &m).map_err(|e| failure(arg, e))?;
    r.notes.extend(notes);
    let points = r.points.iter_mut().map(|p| &mut p.marker);
    mark::qc(&ir, r.markers.iter_mut().chain(points));
    Ok(r)
}
