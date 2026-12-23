use prybar_mdl::ir::{ModelIr, Vec3};

type Ends = (Vec3, Vec3);

/// Units a side may move without being an edit.
const NEAR: f32 = 0.1;

/// Moves the sides of a box of `like` out as far as the file moved those
/// of the meshes: the engine culls by it. Never in, as a box may be far
/// smaller than the mesh and would turn inside out. An empty box stays,
/// studiomdl makes its own then.
pub fn grown(ir: &ModelIr, like: &ModelIr) -> impl Fn(Ends) -> Ends + use<> {
    let moved = ends(ir).zip(ends(like));
    let by = |a: Vec3, b: Vec3, out: f32| {
        [0, 1, 2].map(|c| match a[c] - b[c] {
            d if d * out > NEAR => d,
            _ => 0.0,
        })
    };
    let (low, high) = moved.map_or(([0.0; 3], [0.0; 3]), |(a, b)| {
        (by(a.0, b.0, -1.0), by(a.1, b.1, 1.0))
    });
    move |(min, max)| {
        let add = |p: Vec3, d: Vec3| [0, 1, 2].map(|c| p[c] + d[c]);
        match min == max {
            true => (min, max),
            false => (add(min, low), add(max, high)),
        }
    }
}

/// The ends of all meshes, `None` without any.
fn ends(ir: &ModelIr) -> Option<Ends> {
    let models = ir.body_parts.iter().flat_map(|p| &p.models);
    let places = models.flat_map(|m| &m.vertices).map(|v| v.position);
    places.fold(None, |ends: Option<Ends>, p| {
        let (low, high) = ends.unwrap_or((p, p));
        let pick = |f: fn(f32, f32) -> f32, a: Vec3| [0, 1, 2].map(|c| f(a[c], p[c]));
        Some((pick(f32::min, low), pick(f32::max, high)))
    })
}
