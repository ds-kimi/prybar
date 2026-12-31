use crate::motion::kimodo::bvh;

/// `a` after `b`, as x y z w.
fn times(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let ([ax, ay, az, aw], [bx, by, bz, bw]) = (a, b);
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}

/// A reader multiplies the turns in the order of the channels.
#[test]
fn turns_about_many_axes_come_back() {
    let up = std::f64::consts::FRAC_1_SQRT_2;
    for q in [
        [0.3, 0.4, 0.2, 0.8],
        [-0.5, 0.1, 0.7, -0.3],
        [0.1, -0.9, 0.3, 0.2],
        [up * 0.8, up * 0.6, up * 0.6, up * 0.8],
        [up, 0.0, 0.0, up],
    ] {
        let long = q.iter().map(|v| v * v).sum::<f64>().sqrt();
        let [z, x, y] = bvh::angles(q).map(|d| (d.to_radians() / 2.0).sin_cos());
        let turned = times([0.0, 0.0, z.0, z.1], [x.0, 0.0, 0.0, x.1]);
        let back = times(turned, [0.0, y.0, 0.0, y.1]);
        let same: f64 = back.iter().zip(q).map(|(a, b)| a * b / long).sum();
        assert!((same.abs() - 1.0).abs() < 1e-9, "{q:?}: {back:?}");
    }
}
