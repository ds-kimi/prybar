use prybar_service::model::Animated;
use std::fmt::Write;

pub fn text(m: &Animated) -> String {
    let q = &m.sequence;
    let how = if q.replaced { "replaced" } else { "added" };
    let mut s = format!(
        "ok   {how} {}: {} s, {} frames at {} fps\n",
        q.name, q.seconds, q.frames, q.fps
    );
    for w in &m.warnings {
        let _ = writeln!(s, "     warn: {w}");
    }
    for l in &m.qc_lines {
        let _ = writeln!(s, "     {l}");
    }
    for file in m.project.iter().map(|p| &p.qc).chain(&m.glb) {
        let _ = writeln!(s, "     wrote {}", file.display());
    }
    let compiled = m.project.as_ref().and_then(|p| p.compile.as_ref());
    if let Some(c) = compiled {
        crate::run::import::compiled(&mut s, c);
    }
    s
}
