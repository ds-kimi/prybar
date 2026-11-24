use super::tangent;

/// A triangle facing +Z, image down along world -Y: the tangent follows
/// U and the bitangent `cross(n, t) * w` must point up the image (+Y),
/// whether the U axis is mirrored or not.
#[test]
fn tangent_points_along_u_and_bitangent_up_the_image() {
    let pos = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0, 0.0];
    let nrm = [0.0, 0.0, 1.0].repeat(3);
    let plain = tangent::all(
        &pos,
        &nrm,
        &[0.0, 0.0, 1.0, 0.0, 0.0, 1.0],
        &[vec![0, 1, 2]],
    );
    assert_eq!(&plain[..4], &[1.0, 0.0, 0.0, 1.0]);
    let mirrored = tangent::all(
        &pos,
        &nrm,
        &[1.0, 0.0, 0.0, 0.0, 1.0, 1.0],
        &[vec![0, 1, 2]],
    );
    assert_eq!(&mirrored[..4], &[-1.0, 0.0, 0.0, -1.0]);
    // A vertex no triangle uses still gets a unit tangent.
    let lone = tangent::all(&pos, &nrm, &[0.0; 6], &[]);
    assert!((glam::Vec3::from_slice(&lone[..3]).length() - 1.0).abs() < 1e-6);
}
