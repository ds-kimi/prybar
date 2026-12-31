use crate::cli::{AnimateBeatsArgs, AnimateCheckArgs};
use crate::output::Output;
use prybar_service::model::{self, Checked, Finding};
use prybar_service::Result;

pub fn beats(a: &AnimateBeatsArgs, out: &Output) -> Result<u8> {
    let what = (a.sequence.as_deref(), a.spec.as_deref());
    out.emit(&model::beats(&a.model, what)?, model::beats_text);
    Ok(0)
}

pub fn check(a: &AnimateCheckArgs, out: &Output) -> Result<u8> {
    let found = model::checked(&a.model, a.sequence.as_deref())?;
    out.emit(&found, |all: &Vec<Checked>| {
        let one = |c: &Checked| format!("{}\n{}", c.sequence, findings(&c.findings));
        match all.iter().all(|c| c.findings.is_empty()) {
            true => "ok   nothing found\n".to_owned(),
            false => all.iter().map(one).collect(),
        }
    });
    Ok(0)
}

/// One line for each.
pub fn findings(all: &[Finding]) -> String {
    let one = |f: &Finding| {
        let what = format!("{} {} {}", f.bone, f.amount, f.unit);
        format!("     check: {:.2} s f{} {what}: {}\n", f.t, f.frame, f.hint)
    };
    all.iter().map(one).collect()
}
