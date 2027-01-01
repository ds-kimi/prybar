use super::eye;
use super::pictures::{at, disc, plain, WHITE};
use crate::eye::{faces, paint};

#[test]
fn the_iris_is_painted_where_it_is_projected_and_the_rest_stays() {
    let faces = faces(&eye([0.0, -1.0, 0.0], 0.0), 0);
    let made = paint((&plain(WHITE, 4), [false; 2]), (&disc(), false), &faces);
    assert_eq!(made.size(), (64, 64));
    // The alpha of the base is kept.
    assert_eq!(at(&made, [0.5, 0.5]), [255, 0, 0, 200]);
    assert_eq!(at(&made, [0.1, 0.5]), WHITE);
    assert_eq!(at(&made, [0.5, 0.9]), WHITE);
}

/// `EyeRefract` has noise in the alpha of the iris, and the white of the
/// eye in its color; the base has no say.
#[test]
fn refracting_eyes_are_the_iris_texture_alone() {
    let faces = faces(&eye([0.0, -1.0, 0.0], 0.0), 0);
    let whole = plain([10, 20, 30, 0], 16);
    let made = paint((&plain(WHITE, 4), [false; 2]), (&whole, true), &faces);
    assert!(made.rgba().chunks(4).all(|p| p == [10, 20, 30, 255]));
}
