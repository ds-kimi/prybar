//! What a first agent tripped over.

use prybar_render::{measure, Measure};

use crate::close;
use crate::fixtures::{barrel, slanted, BORE, MUZZLE};

/// The mouth of a pipe cut at a slant, not a ring farther in.
#[test]
fn a_slanted_mouth_is_found() {
    let ask = Measure {
        openings: Some("+x".parse().unwrap()),
        ..Measure::default()
    };
    let r = measure(&slanted(), &ask).unwrap().openings.unwrap();
    let bore = r.iter().find(|o| close(o.radius, BORE)).expect("bore");
    assert!(bore.center.iter().zip(MUZZLE).all(|(a, b)| close(*a, b)));
    assert!((bore.tilt - 45.0).abs() < 0.1, "{bore:?}");
    assert_eq!((&*bore.bone, &*bore.material), ("gun", "steel"));
    // The rear end faces the other way: listed, but not open.
    assert!(r.iter().all(|o| o.open == (o.center[0] > 19.0)), "{r:?}");
}

/// Forward along model -Y is the bone's own -X, a quarter turn back.
#[test]
fn a_new_point_can_be_aimed() {
    let ask = Measure {
        points: vec![
            "a=20,1,4".parse().unwrap(),
            "b=20,1,4:-y@gun".parse().unwrap(),
        ],
        probes: vec!["-x:1.5,4".parse().unwrap()],
        ..Measure::default()
    };
    let r = measure(&barrel(), &ask).unwrap();
    let (a, b) = (&r.points[0].marker, &r.points[1].marker);
    assert_eq!((a.id, b.id), (1, 2));
    assert_eq!(a.axes.unwrap()[0], [1.0, 0.0, 0.0]);
    assert_eq!(
        b.axes.unwrap(),
        [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]]
    );
    let turn = b.transform.unwrap();
    assert!(
        close(turn[0][0], -1.0) && close(turn[1][0], 0.0),
        "{turn:?}"
    );
    assert_eq!(r.probes[0].at, "y=1.5 z=4");
    assert!("a=1,2,3:3d".parse::<prybar_render::Mark>().is_err());
}
