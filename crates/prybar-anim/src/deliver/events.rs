use prybar_mdl::ir;

use crate::{spec::Event, Baked, Error};

/// The events as a sequence stores them: on a frame, as a part of its
/// length.
pub fn events(all: &[Event], baked: &Baked) -> Result<Vec<ir::Event>, Error> {
    let last = baked.frames.len().saturating_sub(1).max(1) as f64;
    let one = |(i, e): (usize, &Event)| {
        let at = format!("events[{i}]");
        let frame = (e.t * baked.fps).round();
        if frame > last {
            let why = format!("{} s is past the end ({:.3} s)", e.t, baked.seconds());
            return Err(Error::spec(format!("{at}.t"), why));
        }
        let missing = || Error::spec(at, "asks for nothing");
        let (event, name, options) = e.stored().ok_or_else(missing)?;
        Ok(ir::Event {
            cycle: (frame / last) as f32,
            event,
            name,
            options,
            ..ir::Event::default()
        })
    };
    let mut out: Vec<ir::Event> = all.iter().enumerate().map(one).collect::<Result<_, _>>()?;
    out.sort_by(|a, b| a.cycle.total_cmp(&b.cycle));
    Ok(out)
}
