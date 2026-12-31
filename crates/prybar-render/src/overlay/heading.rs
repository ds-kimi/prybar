use super::canvas::Canvas;
use crate::camera::Camera;
use crate::view::signed;

/// `from +x  right +Y  up +Z`: with the axes on the picture nobody has
/// to guess whether it is mirrored.
pub fn heading(cam: &Camera, title: &str) -> String {
    match cam.exact {
        true => format!(
            "from {title}  right {}  up {}",
            signed(cam.right),
            signed(cam.up)
        ),
        false => title.to_owned(),
    }
}

/// Darkens what a wide screen does not show, above and below.
pub fn bars(c: &mut Canvas, cam: &Camera) {
    let high = ((1.0 - cam.seen) * 0.5 * c.side as f32).round() as i32;
    for y in [0, c.side - high] {
        c.rect((0, y), (c.side, high), [0, 0, 0, 150]);
    }
}
