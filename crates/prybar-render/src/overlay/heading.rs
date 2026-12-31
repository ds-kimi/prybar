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
