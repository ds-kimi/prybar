use super::lines::Lines;
use crate::Error;

/// Seconds per frame and every number after that. `width` is how many one
/// frame has.
pub fn read(lines: &mut Lines<'_>, width: usize) -> Result<(f64, Vec<f32>), Error> {
    let frames = after(lines, "Frames:")?;
    let frames: usize = frames
        .parse()
        .map_err(|_| lines.broken("Frames: needs a whole number"))?;
    let step = after(lines, "Frame Time:")?;
    let step = step.parse().map_or(0.0, whole);
    if frames == 0 || !(1e-4..=10.0).contains(&step) {
        return Err(lines.broken("there are no frames, or their time makes no sense"));
    }
    // Not the count the file claims: it grows with what is really there. More
    // frames than that are left alone.
    let mut values = Vec::new();
    let want = frames.saturating_mul(width);
    while values.len() < want {
        for word in lines.next("the next frame")?.split_whitespace() {
            values.push(lines.number(word)?);
        }
    }
    if values.len() > want {
        return Err(lines.broken("a frame has more numbers than the joints have channels"));
    }
    Ok((step, values))
}

/// The same time, exactly so many frames a second when it was cut to a few
/// digits: 0.033333 is 30.
fn whole(step: f64) -> f64 {
    let rate = (1.0 / step).round();
    match (rate * step - 1.0).abs() < 1e-3 {
        true => 1.0 / rate,
        false => step,
    }
}

fn after<'a>(lines: &mut Lines<'a>, what: &str) -> Result<&'a str, Error> {
    let line = lines.next(what)?;
    let head = line.get(..what.len());
    let rest = head.filter(|h| h.eq_ignore_ascii_case(what));
    let rest = rest.map(|_| line[what.len()..].trim());
    rest.ok_or_else(|| lines.broken(&format!("{what} should be here")))
}
