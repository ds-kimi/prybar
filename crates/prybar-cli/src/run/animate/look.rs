use crate::cli::{AnimateBeatsArgs, AnimateCheckArgs};
use crate::output::Output;
use prybar_service::model::{self, Checked, Finding, SpecInput, Told};
use prybar_service::Result;

pub fn beats(a: &AnimateBeatsArgs, out: &Output) -> Result<u8> {
    let bones = a.bones.clone().map(SpecInput::from);
    let spec: Vec<_> = a.spec.clone().map(SpecInput::from).into_iter().collect();
    let told = model::beats((&a.model, bones.as_ref()), a.sequence.as_deref(), &spec)?;
    out.emit(&told, |t: &Told| {
        model::beats_text(&t.beats) + &notes(&t.notes)
    });
    Ok(0)
}

pub fn check(a: &AnimateCheckArgs, out: &Output) -> Result<u8> {
    let found = model::checked(&a.model, a.sequence.as_deref())?;
    out.emit(&found, |c: &Checked| {
        let with = c.sequences.len();
        let mut s = format!("ok   {} checked, {with} with findings\n", c.checked);
        if !c.skipped.is_empty() {
            let skipped = c.skipped.len();
            s += &format!("     {skipped} not checked: layers, or without frames to look at\n");
        }
        for f in &c.sequences {
            s += &format!("{}\n{}", f.sequence, findings(&f.checks));
        }
        s + &notes(&c.notes)
    });
    Ok(0)
}

fn notes(all: &[String]) -> String {
    all.iter().map(|n| format!("     note: {n}\n")).collect()
}

/// One line for each.
pub fn findings(all: &[Finding]) -> String {
    let one = |f: &Finding| {
        let what = format!("{} {} {}", f.bone, f.amount, f.unit);
        format!("     check: {:.2} s f{} {what}: {}\n", f.t, f.frame, f.hint)
    };
    all.iter().map(one).collect()
}
