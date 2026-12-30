use crate::cli::RenderArgs;
use crate::output::Output;
use prybar_service::model::{self, RenderOptions, RenderedFile};
use prybar_service::Result;
use std::fmt::Write;

pub fn render(a: &RenderArgs, out: &Output) -> Result<u8> {
    crate::run::png_out(&a.out)?;
    let opts = options(a)?;
    out.progress(&format!("rendering {}", a.model));
    let done = model::render_to(&a.model, &opts, &a.out)?;
    out.emit(&done, text);
    Ok(0)
}

fn options(a: &RenderArgs) -> Result<RenderOptions> {
    let mut opts = RenderOptions {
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
        views: a.view.clone(),
        focus: a.focus.clone(),
        span: a.span,
        slice: a.slice,
        plain: a.plain,
        show: a.show.clone(),
        marks: a.mark.clone(),
        ruler: a.ruler,
        background: None,
    };
    opts.background = match &a.background {
        Some(b) => model::background(b)?,
        None => opts.annotated().then_some(model::BACKDROP),
    };
    Ok(opts)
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
    for m in &rep.markers {
        s += &super::measure::marker(m);
    }
    for n in &rep.notes {
        let _ = writeln!(s, "     note: {n}");
    }
    s
}
