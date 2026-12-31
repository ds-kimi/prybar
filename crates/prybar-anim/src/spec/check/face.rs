use super::number::vector;
use crate::spec::Face;
use crate::Error;

/// The sine of the least angle between two directions that say how a thing
/// is turned.
const APART: f64 = 0.05;

/// The directions of a reach.
pub fn check(at: &str, all: &[Face]) -> Result<(), Error> {
    let at = format!("{at}.face");
    if all.len() > 2 {
        let why = "has over 2 directions: the first is exact, the second as near as can be";
        return Err(Error::spec(at, why));
    }
    let both = all.iter().flat_map(|f| [f.axis.0, f.to.0]);
    for v in both {
        vector(&at, v.to_array())?;
        if v.length() < 1e-6 {
            return Err(Error::spec(at, "has no direction"));
        }
    }
    if let [a, b] = all {
        let same =
            |a: glam::DVec3, b: glam::DVec3| a.normalize().cross(b.normalize()).length() < APART;
        if same(a.axis.0, b.axis.0) || same(a.to.0, b.to.0) {
            let why = "has the same line twice: the second is for the turn around the first";
            return Err(Error::spec(at, why));
        }
    }
    Ok(())
}
