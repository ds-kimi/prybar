use super::options::{motion, options};
use crate::cli::RenderArgs;
use crate::output::Output;
use prybar_service::model::{self, RenderedFile, Trail};
use prybar_service::Result;
use std::fmt::Write;

pub fn render(a: &RenderArgs, out: &Output) -> Result<u8> {
    crate::run::png_out(&a.out)?;
    let mut opts = options(&a.look, motion(&a.motion)?)?;
    (opts.sequence, opts.frame) = (a.sequence.clone(), a.frame);
    opts.grid = a.grid;
    out.progress(&format!("rendering {}", a.model));
    let done = model::render_to(&a.model, &opts, &a.out)?;
    out.emit(&done, text);
    Ok(0)
}

pub fn text(r: &RenderedFile) -> String {
    let rep = &r.report;
    let mut s = format!(
        "ok   {} ({}x{}, {} triangles, {} bytes)\n",
        r.file.display(),
        rep.width,
        rep.height,
        rep.triangles,
        r.bytes
    );
    if let Some(gif) = &r.gif {
        let _ = writeln!(s, "     wrote {}", gif.display());
    }
    for m in &rep.missing {
        let _ = writeln!(s, "     missing: {m} (drawn as a pink/black checker)");
    }
    for m in &rep.markers {
        s += &super::measure::marker(m);
    }
    for t in &rep.trails {
        s += &trail(t);
    }
    for n in &rep.notes {
        let _ = writeln!(s, "     note: {n}");
    }
    s
}

fn trail(t: &Trail) -> String {
    let fastest = t
        .fastest
        .map(|f| format!(", fastest {} a second at {} s", f.speed, f.t));
    let fastest = fastest.unwrap_or_default();
    format!(
        "     trail: {} in {}: {} units{fastest}\n",
        t.name, t.sequence, t.length
    )
}
