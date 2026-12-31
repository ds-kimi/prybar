use super::clock::{range, Clock};
use super::stage::layout;
use super::{times, Film, Take, MAX_CELLS};
use crate::{sheet, Options};

/// Each is worked out for every frame and drawn in every cell.
const MAX_TRAILS: usize = 8;

/// When to show what.
pub struct Plan {
    pub clocks: Vec<Clock>,
    /// Seconds.
    pub range: (f32, f32),
    pub cells: Vec<f32>,
    /// Pixels of a cell.
    pub side: u32,
    /// The frames of the GIF and their delays.
    pub moving: Vec<(f32, u16)>,
    pub note: Option<String>,
}

impl Plan {
    /// The first frame shown of the take asked for.
    pub fn start(&self) -> f32 {
        let (clock, t) = (self.clocks.last(), self.cells.first());
        clock.zip(t).map_or(0.0, |(c, t)| c.frame(*t))
    }
}

pub fn plan(takes: &[Take], film: &Film, opts: &Options) -> Result<Plan, String> {
    check(film, opts)?;
    let clocks: Vec<Clock> = takes.iter().map(Clock::of).collect::<Result<_, _>>()?;
    let range = range(film, &clocks)?;
    let cells = match (film.cells, clocks.last()) {
        (None, Some(c)) => vec![c.frame(opts.frame / c.fps) / c.fps],
        (n, _) => times::even(range, &clocks, n.unwrap_or(1)),
    };
    let lines = takes.len() * sheet::cells(opts) as usize;
    let side = side(opts, layout(cells.len(), lines))?;
    let few = film.cells.is_some_and(|n| n as usize > cells.len());
    let note = few.then(|| format!("Only {} frames in this time, one cell each", cells.len()));
    let moving = film.gif.then(|| times::gif(range, &clocks));
    Ok(Plan {
        moving: moving.unwrap_or_default(),
        clocks,
        range,
        cells,
        side,
        note,
    })
}

/// Rejects what no film can show, with a sentence for the user.
fn check(film: &Film, o: &Options) -> Result<(), String> {
    if film.cells.is_some_and(|n| !(1..=MAX_CELLS).contains(&n)) {
        return Err(format!("Strip must be 1 to {MAX_CELLS} cells"));
    }
    if o.grid > 1 {
        return Err("Grid turns the camera around one moment; name views instead".into());
    }
    if film.trails.len() > MAX_TRAILS {
        return Err(format!("At most {MAX_TRAILS} trails fit one picture"));
    }
    Ok(())
}

/// Side of a cell when `cols` by `rows` of them go in the picture.
fn side(o: &Options, (cols, rows): (u32, u32)) -> Result<u32, String> {
    let side = o.size / cols.max(rows).max(1);
    if side < crate::MIN_SIZE {
        return Err(format!(
            "Size {} is too small for {cols} by {rows} cells: each needs {} pixels",
            o.size,
            crate::MIN_SIZE
        ));
    }
    Ok(side)
}
