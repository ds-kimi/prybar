use glam::{DQuat, DVec3};

use super::known::sprong;
use super::people::{person, stands};
use super::{direction, put, turn};

/// How the joints of somebody are turned who stands with the arms down.
fn stood() -> Vec<(&'static str, DQuat)> {
    let toes = turn(DVec3::X, 25.0);
    vec![
        ("neck", turn(DVec3::X, -60.0)),
        ("l_ankle", toes),
        ("r_ankle", toes),
        ("l_collar", turn(DVec3::Z, 110.0)),
        ("r_collar", turn(DVec3::Z, -110.0)),
        ("l_shoulder", turn(DVec3::Z, 5.0)),
        ("r_shoulder", turn(DVec3::Z, -5.0)),
    ]
}

/// SprongMotion rests with the head in front of the neck and level feet: who
/// stands has those turned.
#[test]
fn a_rest_nobody_can_stand_in_is_set_right() {
    let ir = person(true);
    let turns = stood();
    let text = sprong().write(
        20.0,
        &[(DVec3::Y * 88.0, turns.clone()), (DVec3::Y * 88.0, turns)],
    );
    let b = put(&ir, &text, "", "").unwrap();
    let foot = direction(&ir, &b, 0, ["L Foot", "L Toe0"]);
    let head = direction(&ir, &b, 0, ["Neck1", "Head1"]);
    let own = |a: &str, b: &str| (stands(b) - stands(a)).normalize();
    assert!(
        foot.angle_between(own("L Foot", "L Toe0")).to_degrees() < 20.0,
        "{foot}"
    );
    assert!(
        head.angle_between(own("Neck1", "Head1")).to_degrees() < 6.0,
        "{head}"
    );
    let arm = direction(&ir, &b, 0, ["L Clavicle", "L UpperArm"]);
    assert!(arm.x > 0.9 && direction(&ir, &b, 0, ["L UpperArm", "L Hand"]).z < -0.95);
}
