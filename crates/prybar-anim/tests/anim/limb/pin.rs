use super::body::{body, made, path, GUN, LEFT, RIGHT};

/// The planted end does not move while the limb is pushed around.
#[test]
fn a_planted_end_stays() {
    let ir = body();
    let b = made(
        &ir,
        "\"seconds\": 1, \"end\": \"base\", \"reach\": [{\"bone\": \"L Hand\"}], \"keys\": [\
         {\"t\": 0.5, \"bone\": \"L UpperArm\", \"move\": [-3, 2, 4], \"in\": \"model\"}]",
    )
    .unwrap();
    let hand = path(&ir, &b, LEFT[2]);
    for h in &hand {
        assert!(h.0.distance(hand[0].0) < 0.01 && h.1.dot(hand[0].1).abs() > 0.99999);
    }
    let elbow = path(&ir, &b, LEFT[1]);
    assert!(elbow[15].0.distance(elbow[0].0) > 1.0);
}

/// Both hands on a gun that turns keep their place on it; the other way
/// round one hand carries the gun and the other goes along.
#[test]
fn two_hands_on_one_thing() {
    let ir = body();
    let turn = "\"turn\": {\"axis\": \"x\", \"deg\": 25}, \"move\": [0, 2, 1], \"in\": \"model\"";
    let leads = [
        format!(
            "\"reach\": [{{\"bone\": \"L Hand\", \"to\": \"gun\"}}, {{\"bone\": \"R Hand\", \
             \"to\": \"gun\"}}], \"keys\": [{{\"t\": 0.5, \"bone\": \"gun\", {turn}}}]"
        ),
        "\"follow\": [{\"bones\": [\"gun\"], \"to\": \"R Hand\"}], \"reach\": [{\"bone\": \
         \"L Hand\", \"to\": \"gun\"}, {\"bone\": \"R Hand\", \"at\": [0, -10, 2], \"from\": 0.5, \
         \"blend\": 0.5}]"
            .into(),
    ];
    for lead in leads {
        let b = made(&ir, &format!("\"seconds\": 1, {lead}")).unwrap();
        assert!(b.warnings.is_empty(), "{:?}", b.warnings);
        let [gun, left, right] = [GUN, LEFT[2], RIGHT[2]].map(|i| path(&ir, &b, i));
        let on = |f: usize, h: &[(glam::Vec3, glam::Quat)]| {
            let back = gun[f].1.inverse();
            (back * (h[f].0 - gun[f].0), back * h[f].1)
        };
        assert!(gun[0].0.distance(gun[15].0) > 1.0);
        for f in 0..gun.len() {
            for h in [&left, &right] {
                let (now, was) = (on(f, h), on(0, h));
                assert!(now.0.distance(was.0) < 0.01, "{f}: {now:?} {was:?}");
                assert!(now.1.dot(was.1).abs() > 0.99999);
            }
        }
    }
}
