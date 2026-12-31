use super::{Film, MAX_CELLS};
use crate::Options;

/// Each is worked out for every frame and drawn in every cell.
const MAX_TRAILS: usize = 8;

/// Rejects what no film can show, with a sentence for the user.
pub fn check(film: &Film, o: &Options) -> Result<(), String> {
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
pub fn side(o: &Options, (cols, rows): (u32, u32)) -> Result<u32, String> {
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
