use crate::cli::MeasureArgs;
use crate::output::Output;
use prybar_service::model::Marker;
use prybar_service::model::{self, MeasureOptions};
use prybar_service::Result;

pub fn measure(a: &MeasureArgs, out: &Output) -> Result<u8> {
    let opts = MeasureOptions {
        show: a.show.clone(),
        points: a.point.clone(),
        probes: a.probe.clone(),
        openings: a.openings.clone(),
        focus: a.focus.clone(),
        bodygroups: a.bodygroup.clone(),
        lod: a.lod,
        sequence: a.sequence.clone(),
        frame: a.frame,
        no_includes: a.no_includes,
    };
    let done = model::measure(&a.model, &opts)?;
    out.emit(&done, crate::run::pretty);
    Ok(0)
}

/// One position on a line, for the human output of `render`.
pub fn marker(m: &Marker) -> String {
    let [x, y, z] = m.position;
    let bone = m.bone.as_ref().map(|b| format!(" on {b}"));
    let bone = bone.unwrap_or_default();
    format!("     {}: {} at {x} {y} {z}{bone}\n", m.id, m.name)
}
