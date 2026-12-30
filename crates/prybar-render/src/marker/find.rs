use glam::{Mat4, Vec3};
use prybar_mdl::ir::ModelIr;

use super::{build, own, Focus, Kind, Mark, Marker, MAX_MARKERS};

/// The positions to show, the point to aim at, and a note when some were
/// left out.
pub type Resolved = (Vec<Marker>, Option<Vec3>, Option<String>);

/// Finds everything asked for. The caller's marks come first, so a cut
/// never drops them; a named focus is always among the markers.
pub fn resolve(
    ir: &ModelIr,
    world: &[Mat4],
    (show, marks, focus): (&[Kind], &[Mark], Option<&Focus>),
) -> Result<Resolved, String> {
    let marks = marks.iter().map(|m| own::mark(ir, world, m));
    let mut all = marks.collect::<Result<Vec<_>, _>>()?;
    let target = match focus {
        Some(Focus::Named(n)) => Some(named(ir, world, (&all, n))?),
        _ => None,
    };
    for (i, k) in show.iter().enumerate() {
        if !show[..i].contains(k) {
            all.extend(build::of_kind(ir, world, *k));
        }
    }
    let aim = match focus {
        Some(Focus::Point(p)) => Some(Vec3::from(*p)),
        _ => target.as_ref().map(|t| Vec3::from(t.position)),
    };
    if let Some(t) = target.filter(|t| !all.contains(t)) {
        all.insert(0, t);
    }
    let note = number(&mut all);
    Ok((all, aim, note))
}

/// Drops what cannot be drawn or named, as a broken file can put a bone
/// nowhere, keeps a sane count and gives each its id.
fn number(all: &mut Vec<Marker>) -> Option<String> {
    all.retain(|m| m.position.iter().all(|c| c.is_finite()));
    let found = all.len();
    all.truncate(MAX_MARKERS);
    (1..).zip(all).for_each(|(id, m)| m.id = id);
    (found > MAX_MARKERS)
        .then(|| format!("{found} positions found; only the first {MAX_MARKERS} are kept"))
}

/// A mark, attachment, `origin`, bone or other position by name, any
/// case.
fn named(ir: &ModelIr, world: &[Mat4], (marks, name): (&[Marker], &str)) -> Result<Marker, String> {
    let is =
        |m: &Marker| m.name.eq_ignore_ascii_case(name) && m.position.iter().all(|c| c.is_finite());
    let kinds = Kind::ALL.iter().flat_map(|k| build::of_kind(ir, world, *k));
    let found = marks.iter().cloned().chain(kinds).find(is);
    found.ok_or_else(|| {
        let some: Vec<_> = ir.attachments.iter().take(24).map(|a| a.name.as_str()).collect();
        let (a, b) = (ir.attachments.len(), ir.bones.len());
        format!(
            "focus `{name}` not found; use x,y,z, origin, one of the {b} bones or {a} attachments: {}",
            some.join(", ")
        )
    })
}
