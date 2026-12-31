use super::clock::{range, Clock};
use super::stage::layout;
use super::{check, times, Film, Take};
use crate::{sheet, Options};

/// When to show what.
pub struct Plan {
    pub clocks: Vec<Clock>,
    /// Seconds.
    pub range: (f32, f32),
    pub cells: Vec<f32>,
    /// Pixels of a cell.
    pub side: u32,
    pub note: Option<String>,
}

pub fn plan(takes: &[Take], film: &Film, opts: &Options) -> Result<Plan, String> {
    check::check(film, opts)?;
    let clocks: Vec<Clock> = takes.iter().map(Clock::of).collect::<Result<_, _>>()?;
    let range = range(film, &clocks)?;
    let cells = match (film.cells, clocks.first()) {
        (None, Some(c)) => vec![c.frame(opts.frame / c.fps) / c.fps],
        (n, _) => times::even(range, &clocks, n.unwrap_or(1)),
    };
    let lines = takes.len() * sheet::cells(opts) as usize;
    let side = check::side(opts, layout(cells.len(), lines))?;
    let few = film.cells.is_some_and(|n| n as usize > cells.len());
    let note = few.then(|| format!("Only {} frames in this time, one cell each", cells.len()));
    Ok(Plan {
        clocks,
        range,
        cells,
        side,
        note,
    })
}
