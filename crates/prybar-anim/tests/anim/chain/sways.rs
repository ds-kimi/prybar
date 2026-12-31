use super::rope::{frames, made, rope};

/// A tail keeps its shape, comes after what moves it, and is back in it.
#[test]
fn a_stiff_one_lags_behind() {
    let (ir, first) = rope(6);
    let ask = "\"seconds\": 3, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope5\", \"stiffness\": 0.3, \
               \"damping\": 0.4}], \"keys\": [{\"t\": 0.3, \"bone\": \"rope0\", \"turn\": {\"axis\": \"z\", \
               \"deg\": 60}}]";
    let all = frames(&ir, &made(&ir, ask), first);
    assert!(all[0][5].0.distance(glam::Vec3::new(10.0, -12.0, 10.0)) < 0.01);
    let turned = |f: usize| {
        let line = all[f][5].0 - all[f][0].0;
        line.y.atan2(line.x).to_degrees()
    };
    assert!(turned(9) < 50.0, "{}", turned(9));
    assert!((turned(90) - 60.0).abs() < 1.0, "{}", turned(90));
}

/// Once around with a loop it is where it was, and as fast.
#[test]
fn a_loop_closes() {
    let (ir, first) = rope(8);
    let ask =
        "\"seconds\": 1, \"loop\": true, \"chain\": [{\"from\": \"rope0\", \"to\": \"rope7\"}], \
               \"keys\": [{\"t\": 0.5, \"bone\": \"rope0\", \"move\": [5, 0, 0]}]";
    let b = made(&ir, ask);
    let all = frames(&ir, &b, first);
    assert!(b.warnings.is_empty(), "{:?}", b.warnings);
    let tip = |f: usize| all[f][7].0;
    assert!(tip(0).distance(tip(30)) < 1e-3 && tip(0).distance(tip(15)) > 1.0);
    let (end, start) = (tip(30) - tip(29), tip(1) - tip(0));
    assert!(end.distance(start) < 0.5, "{end} {start}");
}
