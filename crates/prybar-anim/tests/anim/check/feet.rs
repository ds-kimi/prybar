use super::body::body;
use super::found;
use prybar_anim::check::Check;

#[test]
fn feet_that_slide() {
    let all = found(&body(), 0, |p, k| p[0].position[0] += 12.0 * k);
    let slide = |f: &str| (Check::FootSlide, f.to_owned());
    assert_eq!(all, [slide("Bip01 L Foot"), slide("Bip01 R Foot")]);
}

#[test]
fn feet_under_the_ground() {
    let all = found(&body(), 0, |p, k| {
        p[0].position[2] -= 10.0 * (k * std::f32::consts::PI).sin()
    });
    assert!(all.iter().all(|f| f.0 == Check::Floor), "{all:?}");
    assert_eq!(all.len(), 2);
}
