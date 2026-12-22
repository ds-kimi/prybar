//! What Blender does to a file, measured: `prybar import` relies on each
//! of these, so a Blender update that changes one must fail loudly.

mod defaults;
mod expected;
mod probe;

pub use defaults::defaults;
pub use expected::expected;
pub use probe::probe;

/// `(what, whether it held, numbers)`.
pub type Fact = (&'static str, bool, String);

pub fn line((what, held, more): &Fact) -> String {
    let mark = if *held { "ok" } else { "NO" };
    let more = if more.is_empty() {
        String::new()
    } else {
        format!(": {more}")
    };
    format!("{mark} {what}{more}")
}
