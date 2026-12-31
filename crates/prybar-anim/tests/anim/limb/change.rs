// limits: allow fns -- one test for each way a limb changes hands
use glam::{Quat, Vec3};
use prybar_mdl::ir::ModelIr;

use super::body::{body, made, path, LEFT};

/// The most any of the arm's bones moves and turns between two frames.
fn steps(ir: &ModelIr, rest: &str) -> (f32, f32) {
    let b = made(ir, &format!("\"seconds\": 1, \"fps\": 100, {rest}")).unwrap();
    let mut most = (0.0f32, 0.0f32);
    for i in LEFT {
        for w in path(ir, &b, i).windows(2) {
            most.0 = most.0.max(w[0].0.distance(w[1].0));
            most.1 = most.1.max(w[0].1.angle_between(w[1].1).to_degrees());
        }
    }
    most
}

/// From one way of being bent to the next without a jump: a roll that ends,
/// a hand taken over by a follow, an arm that hangs on something that turns.
#[test]
fn nothing_jumps_between_goals() {
    let ir = body();
    let gun = "\"keys\": [{\"t\": 1, \"bone\": \"gun\", \"move\": [3, 1, 2], \"in\": \"model\"}]";
    let to = "{\"bone\": \"L Hand\", \"at\": [0, -9, 6]";
    let all = [
        format!("\"reach\": [{to}, \"roll\": 40, \"from\": 0.4}}, {{\"bone\": \"L Hand\", \"to\": \"gun\", \"from\": 0.6}}]"),
        format!("{gun}, \"reach\": [{to}, \"from\": 0.4, \"till\": 0.6}}], \"follow\": [{{\"bones\": [\"L Hand\"], \"to\": \"gun\", \"from\": 0.6}}]"),
        format!("{gun}, \"reach\": [{to}, \"from\": 0.4, \"till\": 0.6}}], \"follow\": [{{\"bones\": [\"L UpperArm\"], \"to\": \"gun\"}}]"),
        format!("\"reach\": [{to}, \"from\": 0.3, \"till\": 0.4, \"blend\": 0.3}}, {{\"bone\": \"L Hand\", \"at\": [3, -12, 2], \"from\": 0.8, \"blend\": 0.3}}]"),
    ];
    for one in all {
        let (far, turn) = steps(&ir, &one);
        assert!(far < 1.2 && turn < 12.0, "{far} {turn}\n{one}");
    }
}

/// Taken by a follow where the reach had it, it stays there.
#[test]
fn a_follow_takes_what_a_reach_brought() {
    let ir = body();
    let ask = "\"seconds\": 1, \"reach\": [{\"bone\": \"L Hand\", \"to\": \"gun\", \"at\": [0, 0, 2], \
               \"from\": 0.4, \"till\": 0.5}], \"follow\": [{\"bones\": [\"L Hand\"], \"to\": \"gun\", \
               \"from\": 0.5}]";
    let hand = path(&ir, &made(&ir, ask).unwrap(), LEFT[2]);
    assert!(hand[15].0.distance(hand[30].0) < 1e-3);
}

/// There at the start, and at once on its way back.
#[test]
fn it_can_start_at_its_goal() {
    let ir = body();
    let ask =
        "\"seconds\": 1, \"reach\": [{\"bone\": \"L Hand\", \"at\": [0, -9, 6], \"till\": 0}]";
    let hand = path(&ir, &made(&ir, ask).unwrap(), LEFT[2]);
    assert!(hand[0].0.distance(Vec3::new(0.0, -9.0, 6.0)) < 1e-3);
    assert!(hand[30].0.distance(hand[0].0) > 1.0);
}

/// Pulled off its arm by what it follows, a hand is back on it when it
/// reaches, and says that it cannot get there.
#[test]
fn an_arm_is_never_stretched() {
    let ir = body();
    let ask = "\"seconds\": 1, \"follow\": [{\"bones\": [\"L Hand\"], \"to\": \"gun\"}], \"keys\": \
               [{\"t\": 0, \"bone\": \"gun\", \"move\": [0, -15, 0], \"in\": \"model\"}], \"reach\": \
               [{\"bone\": \"L Hand\", \"at\": [7, -25, 0], \"from\": 0.5}]";
    let b = made(&ir, ask).unwrap();
    let [low, hand] = [LEFT[1], LEFT[2]].map(|i| path(&ir, &b, i)[20].0);
    assert!((low.distance(hand) - 9.0).abs() < 1e-3);
    assert!(
        b.warnings[0].contains("6.00 units short"),
        "{:?}",
        b.warnings
    );
}

/// The body of a loop does not end where it starts: the hand that is
/// planted does not notice.
#[test]
fn planted_while_a_loop_closes() {
    let mut ir = body();
    for (f, pose) in ir.animations[1].frames.iter_mut().enumerate() {
        pose[LEFT[0]].position[2] += f as f32;
        let turn = Quat::from_rotation_z(f as f32 * 0.05);
        pose[LEFT[1]].quat = (Quat::from_array(pose[LEFT[1]].quat) * turn).to_array();
    }
    let ask = "\"base\": {\"sequence\": \"grip\"}, \"fps\": 60, \"loop\": true, \"reach\": [{\"bone\": \"L Hand\"}]";
    let b = made(&ir, ask).unwrap();
    let hand = path(&ir, &b, LEFT[2]);
    assert!(
        hand.iter().all(|h| h.0.distance(hand[0].0) < 0.01),
        "{hand:?}"
    );
    let arm = path(&ir, &b, LEFT[0]);
    assert!(arm[0].0.distance(arm[arm.len() - 1].0) < 1e-3 && arm[12].0.distance(arm[0].0) > 1.0);
}
