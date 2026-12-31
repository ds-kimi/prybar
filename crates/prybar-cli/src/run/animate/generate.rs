use crate::cli::{AnimateGenerateArgs, AnimateSetupArgs};
use crate::output::Output;
use prybar_service::model::{self, GenerateOptions, Generated, MotionSetup};
use prybar_service::Result;
use std::fmt::Write;

pub fn generate(a: &AnimateGenerateArgs, out: &Output) -> Result<u8> {
    let opts = GenerateOptions {
        prompt: a.prompt.clone(),
        seconds: a.seconds,
        seed: a.seed,
        seeds: a.seeds,
        provider: a.provider.parse()?,
        yes: a.yes,
        path: a.path.clone(),
        out: a.out.clone(),
        like: a.like.clone(),
        name: a.name.clone(),
        overwrite: a.overwrite,
    };
    let made = model::generate(&opts, &|m| out.progress(m))?;
    out.emit(&made, clips);
    Ok(crate::run::batch_code(made.clips.len(), &made.failures))
}

fn clips(g: &Generated) -> String {
    let mut s = String::new();
    if !g.unknown_words.is_empty() {
        let words = g.unknown_words.join(", ");
        let _ = writeln!(s, "     warn: the model does not know: {words}");
    }
    for c in &g.clips {
        let _ = writeln!(s, "ok   seed {}: {}", c.seed, c.spec.display());
        if let Some(p) = &c.picture {
            let _ = writeln!(s, "     look at {}", p.display());
        }
        if let Some(m) = &c.made {
            s += &super::text::notes(m);
            s += &super::look::findings(&m.checks);
        }
    }
    for f in &g.failures {
        let _ = writeln!(s, "fail {}: {}", f.input, f.error);
    }
    s
}

/// Asking what is missing is no failure.
pub fn setup(a: &AnimateSetupArgs, out: &Output) -> Result<u8> {
    let mut tenth = 0;
    let mut progress = |done: u64, total: Option<u64>| {
        let now = total.map_or(0, |t| done * 10 / t.max(1));
        if now > tenth {
            tenth = now;
            out.progress(&format!("downloading: {now}0 %"));
        }
    };
    let now = match a.yes {
        true => model::motion_setup(&mut progress)?,
        false => model::motion_ready()?,
    };
    out.emit(&now, needs);
    Ok(0)
}

fn needs(m: &MotionSetup) -> String {
    let (size, file) = (m.bytes, m.model_file.display());
    let there = if m.model_installed { "ok  " } else { "miss" };
    let mut s = format!("{there} model {file}\n");
    let _ = writeln!(s, "     from {}", m.source);
    let _ = writeln!(s, "     {size} bytes, SHA-256 {}", m.sha256);
    let _ = writeln!(s, "     {}, {}", m.license, m.credit);
    match &m.program {
        Some(p) => _ = writeln!(s, "ok   program {}", p.display()),
        None => s += "miss program\n",
    }
    for n in &m.next {
        let _ = writeln!(s, "     next: {n}");
    }
    s
}
