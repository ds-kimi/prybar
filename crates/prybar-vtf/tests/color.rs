use prybar_vtf::Image;

fn pixel(rgba: [u8; 4]) -> Image {
    Image {
        width: 1,
        height: 1,
        rgba: rgba.to_vec(),
    }
}

#[test]
fn normals_flip_and_flatten() {
    let mut image = pixel([218, 128, 218, 77]);
    image.strengthen(1.0);
    assert_eq!(image.rgba, [218, 128, 218, 77], "45 degrees stay");
    image.strengthen(0.0);
    assert_eq!(image.rgba, [128, 128, 255, 77]);
    let mut image = pixel([1, 2, 3, 4]);
    image.flip_green();
    assert_eq!(image.rgba, [1, 253, 3, 4]);
}

/// Half the light is 188 of 255 in sRGB; alpha has no curve.
#[test]
fn tint_works_in_linear_light() {
    let mut image = pixel([255, 255, 100, 200]);
    image.tint([0.5, 0.0, 1.0, 0.5]);
    assert_eq!(image.rgba, [188, 0, 100, 100]);
}
