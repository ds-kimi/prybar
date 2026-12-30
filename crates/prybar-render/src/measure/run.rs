use glam::{Mat4, Vec3};
use prybar_mdl::ir::ModelIr;
use prybar_scene::mesh::Bounds;

use super::soup::Soup;
use super::{opening, point, probe, Measure, Measured, Opening};
use crate::marker::{self, tidy};
use crate::{pick, pose};

/// Each scans every triangle; more in one call is a mistake.
const MAX_ASKED: usize = 64;

/// Measures `ir` as `m` asks. Fails on a pick, sequence, bone or focus
/// the model does not have, or a model with no triangles.
pub fn measure(ir: &ModelIr, m: &Measure) -> Result<Measured, String> {
    check(m)?;
    let mut notes = pick::check(ir, &m.pick)?;
    let scene = prybar_scene::mesh::build(ir, &m.pick)?;
    let posed = pose::posed(ir, &scene, (m.sequence, m.frame))?;
    let (soup, b) = (
        Soup::new(ir, &scene, &posed.vertices),
        Bounds::of(&posed.vertices),
    );
    let asked = (&m.show[..], &m.points[..], m.focus.as_ref());
    let (mut markers, focus, cut) = marker::resolve(ir, &posed.world, asked)?;
    markers.retain(|k| k.kind != marker::Kind::Mark);
    let (openings, few) = openings(ir, (m, &posed.world), (&soup, focus), &b)?;
    notes.extend(posed.note.into_iter().chain(cut).chain(few));
    let points = m.points.iter();
    let points = (1..).zip(points);
    let points = points.map(|(id, p)| point::check(ir, &posed.world, &soup, (id, p)));
    let seq = m.sequence.and_then(|i| ir.sequences.get(i));
    Ok(Measured {
        bounds_min: tidy(b.min.into()),
        bounds_max: tidy(b.max.into()),
        sequence: seq.map(|s| s.name.clone()),
        frame: posed.frame,
        markers,
        points: points.collect::<Result<_, _>>()?,
        probes: m.probes.iter().map(|p| probe::look(&soup, p)).collect(),
        openings,
        notes,
    })
}

fn check(m: &Measure) -> Result<(), String> {
    if m.points.len().max(m.probes.len()) > MAX_ASKED {
        return Err(format!(
            "At most {MAX_ASKED} points and {MAX_ASKED} probes at a time"
        ));
    }
    match m.frame.is_finite() {
        true => Ok(()),
        false => Err("Frame must be a finite number".into()),
    }
}

/// The openings found, when asked for, and a note on them.
type Found = (Option<Vec<Opening>>, Option<String>);

fn openings(
    ir: &ModelIr,
    (m, world): (&Measure, &[Mat4]),
    (soup, focus): (&Soup, Option<Vec3>),
    b: &Bounds,
) -> Result<Found, String> {
    let Some(toward) = &m.openings else {
        return Ok((None, None));
    };
    let dir = opening::direction(ir, world, toward)?;
    let size = Vec3::from(b.max).distance(b.min.into()).max(1e-3);
    let (found, note) = opening::find(soup, (dir, focus), size);
    Ok((Some(found), note))
}
