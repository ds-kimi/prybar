use crate::bake::plan::inside;
use crate::spec::Reach;
use crate::Error;

/// Seconds to get somewhere when the spec does not say.
const BLEND: f64 = 0.15;

/// When it sets out, is there, has bent as it should, lets go and is back.
pub fn times((at, r): (&str, &Reach), seconds: f64) -> Result<[f64; 5], Error> {
    let from = inside(&format!("{at}.from"), r.from.unwrap_or(0.0), seconds)?;
    let till = r.till.map(|t| inside(&format!("{at}.till"), t, seconds));
    // Held at the very end is held for good.
    let till = till.transpose()?.filter(|t| *t < seconds);
    let till = till.unwrap_or(f64::INFINITY);
    let blend = r.blend.unwrap_or(BLEND);
    // What stays where it is has nowhere to go to first.
    let placed = r.at.is_some() || r.like.is_some() || r.by.is_some();
    let turned = !r.turn.is_empty() || !r.face.is_empty() || r.roll != 0.0;
    let stays = !placed && !turned;
    let (start, bent) = if stays {
        (from, from + blend)
    } else {
        (from - blend, from)
    };
    if till <= from && blend == 0.0 {
        let why = "is there for no time: give a later \"till\" or a \"blend\"";
        return Err(Error::spec(at, why));
    }
    Ok([start.max(0.0), from, bent, till, till + blend])
}
