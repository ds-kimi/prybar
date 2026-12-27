use crate::cli::RenderArgs;
use crate::output::Output;
use prybar_service::model::{self, RenderOptions, RenderedFile};
use prybar_service::Result;
use std::fmt::Write;

pub fn render(a: &RenderArgs, out: &Output) -> Result<u8> {
    super::png_out(&a.out)?;
    let opts = RenderOptions {
        with: a.with.clone(),
        size: a.size,
        yaw: a.yaw,
        pitch: a.pitch,
        bodygroups: a.bodygroup.clone(),
        skin: a.skin,
        lod: a.lod,
        sequence: a.sequence.clone(),
        frame: a.frame,
        no_includes: a.no_includes,
        grid: a.grid,
        background: model::background(&a.background)?,
    };
    out.progress(&format!("rendering {}", a.model));
    let done = model::render_to(&a.model, &opts, &a.out)?;
    out.emit(&done, text);
    Ok(0)
}

fn text(r: &RenderedFile) -> String {
    let rep = &r.report;
    let mut s = format!(
        "ok   {} ({}x{}, {} triangles, {} bytes)\n",
        r.file.display(),
        rep.width,
        rep.height,
        rep.triangles,
        r.bytes
    );
    for m in &rep.missing {
        let _ = writeln!(s, "     missing: {m} (drawn as a pink/black checker)");
    }
    for n in &rep.notes {
        let _ = writeln!(s, "     note: {n}");
    }
    s
}
