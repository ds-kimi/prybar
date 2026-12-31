use prybar_mdl::ir::ModelIr;

use super::fingers::{fingers, turns};
use super::{Fingers, Formed};
use crate::bake::names::Names;
use crate::bake::plan::inside;
use crate::spec::{Ease, End};
use crate::{Error, Spec};

/// The hands a spec shapes.
pub fn all(
    spec: &Spec,
    (ir, seconds): (&ModelIr, f64),
    names: &Names<'_>,
    warnings: &mut Vec<String>,
) -> Result<Vec<Fingers>, Error> {
    let mut out: Vec<Fingers> = Vec::new();
    for (i, h) in spec.hand.iter().enumerate() {
        let at = format!("hand[{i}]");
        let hand = names.bone(&format!("{at}.bone"), &h.bone)?;
        let t = inside(&format!("{at}.t"), h.t, seconds)?;
        if !out.iter().any(|f| f.hand == hand) {
            out.push(fingers(&at, ir, hand)?);
        }
        let Some(own) = out.iter_mut().find(|f| f.hand == hand) else {
            continue;
        };
        if own.points.iter().any(|p| p.t == t) {
            return Err(Error::spec(at, format!("already has a shape at {t} s")));
        }
        own.points.push(Formed {
            t,
            ease: h.ease,
            amount: h.amount.unwrap_or(1.0),
            turns: turns((&at, h), ir, &own.bones, warnings)?,
        });
    }
    out.iter_mut().for_each(|f| close(f, spec, seconds));
    Ok(out)
}

/// Adds the ends nobody wrote, as for the keys of a bone.
fn close(f: &mut Fingers, spec: &Spec, seconds: f64) {
    f.points.sort_by(|a, b| a.t.total_cmp(&b.t));
    let base = |t| Formed {
        t,
        ease: Ease::InOut,
        amount: 0.0,
        turns: None,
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
