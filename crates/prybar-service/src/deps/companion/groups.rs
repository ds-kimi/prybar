use super::own;
use crate::deps::walk::Walk;
use crate::deps::{Dep, Kind};
use crate::source::is_group;
use crate::texture::{Place, Sources};
use prybar_mdl::ModelIr;

/// The sequence groups of a GoldSrc model: `<name>01.mdl` and on, up to
/// the first gap, as the engine numbers them. `barrel01.mdl` may as well
/// be another model, which only its content tells.
pub(super) fn groups(
    walk: &mut Walk,
    sources: &Sources,
    path: &str,
    disk: Option<&str>,
    ir: &ModelIr,
) {
    let stem = path.strip_suffix(".mdl").unwrap_or(path);
    let last = if ir.version <= 14 { 99 } else { 0 };
    for i in 1..=last {
        let suffix = format!("{i:02}.mdl");
        let file = format!("{stem}{suffix}");
        let Some(at) = own(sources, path, disk, &suffix) else {
            return;
        };
        let data = match at.place {
            Place::Loose => std::fs::read(&at.file).ok(),
            _ => sources.read(&file).ok().flatten().map(|f| f.bytes),
        };
        if !data.is_some_and(|d| is_group(&d)) {
            return;
        }
        walk.add(Dep::at(Kind::Companion, &file, Some(at), Some(path)));
    }
}
