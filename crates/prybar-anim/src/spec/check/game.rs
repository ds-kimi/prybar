use super::number::{name, time, within};
use crate::spec::{Event, Spec};
use crate::{Error, MAX_EVENTS, MAX_NAME};

/// What only the game reads.
pub fn check(spec: &Spec) -> Result<(), Error> {
    for (at, fade) in [("fade_in", spec.fade_in), ("fade_out", spec.fade_out)] {
        fade.map_or(Ok(()), |f| within(at, f, 0.0, 10.0))?;
    }
    for (bone, w) in &spec.weights {
        name("weights", bone)?;
        within(&format!("weights.{bone}"), *w, 0.0, 1.0)?;
    }
    if let Some(a) = &spec.activity {
        name("activity", a)?;
        if !a.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            return Err(Error::spec("activity", "is letters, digits and _ only"));
        }
    }
    let events = spec.events.iter().flatten();
    if events.clone().count() > MAX_EVENTS {
        return Err(Error::Limit(format!(
            "events has over {MAX_EVENTS} entries"
        )));
    }
    for (i, e) in events.enumerate() {
        event(&format!("events[{i}]"), e)?;
    }
    Ok(())
}

fn event(at: &str, e: &Event) -> Result<(), Error> {
    time(&format!("{at}.t"), e.t)?;
    let Some((_, engine, options)) = e.stored() else {
        let why = "needs one of \"sound\", \"id\" and \"name\" (muzzle_flash, eject_brass or \
                   AE_...), and \"options\" only with the last two";
        return Err(Error::spec(at, why));
    };
    let plain = |s: &str| !s.contains(['"', '\n', '\r', '{', '}']);
    let word = engine
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_');
    // The engine keeps 64 bytes, the last a zero.
    if !plain(&options) || options.len() > 63 || !word || engine.len() > MAX_NAME {
        let why = "holds quotes, braces or line breaks, or is over 63 bytes long";
        return Err(Error::spec(at, why));
    }
    Ok(())
}
