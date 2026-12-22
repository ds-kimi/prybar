use glam::{DQuat, DVec4};

/// How a channel goes from key to key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Between {
    Step,
    Linear,
    Cubic,
}

impl Between {
    /// glTF's name for it; linear when absent.
    pub fn named(name: Option<&str>) -> Self {
        match name {
            Some("STEP") => Between::Step,
            Some("CUBICSPLINE") => Between::Cubic,
            _ => Between::Linear,
        }
    }

    /// Values stored per key: a cubic one has a tangent on each side.
    pub fn per_key(self) -> usize {
        match self {
            Between::Cubic => 3,
            _ => 1,
        }
    }
}

/// The value `k` of the way from key `a` to key `b`, `span` seconds
/// apart. `get` reads the stored values.
pub fn value(
    how: Between,
    get: impl Fn(usize) -> Option<DVec4>,
    ((a, b), k, span): ((usize, usize), f64, f64),
    turns: bool,
) -> Option<DVec4> {
    let per = how.per_key();
    // The middle one of three is the value itself.
    let (from, to) = (get(a * per + per / 2)?, get(b * per + per / 2)?);
    Some(match how {
        _ if k <= 0.0 => from,
        Between::Step => from,
        Between::Linear if turns => slerp(from, to, k),
        Between::Linear => from.lerp(to, k),
        Between::Cubic => {
            let (leave, reach) = (get(a * per + 2)? * span, get(b * per)? * span);
            let (k2, k3) = (k * k, k * k * k);
            from * (2.0 * k3 - 3.0 * k2 + 1.0)
                + leave * (k3 - 2.0 * k2 + k)
                + to * (3.0 * k2 - 2.0 * k3)
                + reach * (k3 - k2)
        }
    })
}

fn slerp(a: DVec4, b: DVec4, k: f64) -> DVec4 {
    let unit = |v: DVec4| DQuat::from_vec4(v.normalize_or(DVec4::W));
    unit(a).slerp(unit(b), k).into()
}
