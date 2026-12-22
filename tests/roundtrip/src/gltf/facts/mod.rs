//! What Blender does to a file, measured: `prybar import` relies on each
//! of these, so a Blender update that changes one must fail loudly.

mod defaults;
mod expected;
mod probe;

use crate::picture;
pub use defaults::defaults;
pub use expected::expected;
pub use probe::probe;

/// `(what, whether it held, numbers)`.
pub type Fact = (&'static str, bool, String);

/// Two renders of the bind pose; `None` when nothing is visible, as with
/// a body group whose first choice is blank.
pub fn picture(a: &Option<Vec<u8>>, b: &Option<Vec<u8>>) -> Result<Fact, String> {
    let (held, more) = match (a, b) {
        (None, None) => (true, "nothing visible".to_owned()),
        (Some(a), Some(b)) => {
            let changed = picture::diff(a, b, false)?;
            let more = format!("{:.2}% of the model's pixels changed", changed * 100.0);
            (changed <= picture::LIMIT, more)
        }
        _ => (false, "only one shows anything".to_owned()),
    };
    Ok(("renders the same", held, more))
}

pub fn line((what, held, more): &Fact) -> String {
    let mark = if *held { "ok" } else { "NO" };
    let more = if more.is_empty() {
        String::new()
    } else {
        format!(": {more}")
    };
    format!("{mark} {what}{more}")
}
