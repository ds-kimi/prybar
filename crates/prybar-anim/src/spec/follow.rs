use serde::Deserialize;

/// Bones that go where another one goes, as if it held them. They keep
/// the place they have when it starts, so nothing jumps, and stay where
/// they are left when it stops. Of two at the same time the later in the
/// list counts.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Follow {
    pub bones: Vec<String>,
    /// A bone, or `model` to stay in place.
    pub to: String,
    /// From the start when absent.
    pub from: Option<f64>,
    /// To the end when absent.
    pub till: Option<f64>,
    #[serde(default)]
    pub keep: Keep,
    /// Seconds in which they slide from where they were taken to where
    /// the base has them relative to `to`: a magazine into its gun.
    pub seat: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Keep {
    /// Held still.
    #[default]
    Offset,
    /// What they do in the base relative to `to` goes on: a slide that
    /// moves back on a gun that is turned.
    Motion,
}
