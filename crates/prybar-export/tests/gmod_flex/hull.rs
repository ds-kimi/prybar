/// The hull where the collision SMD is: that of a static prop is written
/// turned back, as studiomdl turns it again.
pub fn authored_hull(ir: &prybar_mdl::ModelIr) -> ([f32; 3], [f32; 3]) {
    let (a, b) = (ir.hull_min, ir.hull_max);
    match ir.flags & 0x10 != 0 {
        true => ([a[1], -b[0], a[2]], [b[1], -a[0], b[2]]),
        false => (a, b),
    }
}
