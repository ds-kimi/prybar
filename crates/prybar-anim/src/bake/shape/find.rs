use prybar_mdl::ir::ModelIr;

use super::fingers::{fingers, turns};
use super::{Finger, Formed};
use crate::bake::names::Names;
use crate::bake::plan::inside;
use crate::spec::{Ease, End};
use crate::{Error, Spec};

/// The fingers a spec shapes, bone by bone.
pub fn all(
    spec: &Spec,
    (ir, seconds): (&ModelIr, f64),
    names: &Names<'_>,
    warnings: &mut Vec<String>,
) -> Result<Vec<Finger>, Error> {
    let mut out: Vec<Finger> = Vec::new();
    for (i, h) in spec.hand.iter().enumerate() {
        let at = format!("hand[{i}]");
        let t = inside(&format!("{at}.t"), h.t, seconds)?;
        let (bones, row) = fingers((&at, h), ir, names)?;
        let turns = turns((&at, h), ir, (&bones, &row), warnings)?;
        for (n, &bone) in bones.iter().enumerate() {
            let formed = Formed {
                t,
                ease: h.ease,
                amount: h.amount.unwrap_or(1.0),
                turn: turns.as_ref().map(|turns| turns[n]),
                of: bones.len(),
            };
            add(&mut out, bone, formed, &at)?;
        }
    }
    out.iter_mut().for_each(|f| close(f, spec, seconds));
    Ok(out)
}

/// At one time a shape for fewer bones goes before one for more.
fn add(all: &mut Vec<Finger>, bone: usize, new: Formed, at: &str) -> Result<(), Error> {
    let Some(finger) = all.iter_mut().find(|f| f.bone == bone) else {
        let points = vec![new];
        all.push(Finger { bone, points });
        return Ok(());
    };
    match finger.points.iter_mut().find(|p| p.t == new.t) {
        Some(old) if old.of == new.of => {
            let why = format!("already has a shape at {} s", new.t);
            return Err(Error::spec(at, why));
        }
        Some(old) if old.of > new.of => *old = new,
        Some(_) => {}
        None => finger.points.push(new),
    }
    Ok(())
}

/// Adds the ends nobody wrote, as for the keys of a bone.
fn close(f: &mut Finger, spec: &Spec, seconds: f64) {
    f.points.sort_by(|a, b| a.t.total_cmp(&b.t));
    let base = |t| Formed {
        t,
        ease: Ease::InOut,
        amount: 0.0,
        turn: None,
        of: usize::MAX,
    };
    if f.points[0].t > 0.0 {
        f.points.insert(0, base(0.0));
    }
    let open = f.points.last().is_some_and(|p| p.t < seconds);
    if open && spec.end == End::Base {
        f.points.push(base(seconds));
    } else if open && spec.looping {
        let first = f.points[0].clone();
        f.points.push(Formed {
            t: seconds,
            ease: Ease::InOut,
            ..first
        });
    }
}
