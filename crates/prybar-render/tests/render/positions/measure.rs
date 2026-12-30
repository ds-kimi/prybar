//! Positions as numbers, on a barrel whose muzzle is known.

use prybar_render::{measure, Kind, Measure, Measured};

use crate::close;
use crate::fixtures::{barrel, cube, BORE, MUZZLE};

fn run(m: Measure) -> Measured {
    measure(&barrel(), &m).unwrap()
}

#[test]
fn the_muzzle_is_found_with_its_bore() {
    for toward in ["+x", "muzzle"] {
        let r = run(Measure {
            openings: Some(toward.parse().unwrap()),
            focus: Some("20,1,4".parse().unwrap()),
            ..Measure::default()
        });
        let o = r.openings.unwrap();
        let bore = o.iter().find(|o| close(o.radius, BORE)).expect("bore");
        assert!(bore.center.iter().zip(MUZZLE).all(|(a, b)| close(*a, b)));
        assert!(bore.open && close(bore.depth.unwrap(), 6.0), "{bore:?}");
        assert!(o.iter().any(|o| close(o.radius, 1.0)), "{o:?}");
    }
    // The back is an open tube end with nothing round inside it.
    let square = Measure {
        openings: Some("+x".parse().unwrap()),
        ..Measure::default()
    };
    let r = measure(&cube(), &square).unwrap();
    assert!(r.openings.unwrap().is_empty() && !r.notes.is_empty());
}

#[test]
fn a_probe_reads_the_ruler_s_units() {
    let look = |s: &str| {
        let m = Measure {
            probes: vec![s.parse().unwrap()],
            ..Measure::default()
        };
        run(m).probes.remove(0)
    };
    // Into the bore, onto the lip, past the barrel, and from above.
    assert!(close(look("+x:1.1,4.1").hits[0].position[0], 14.0));
    let lip = look("+x:1.72,4");
    assert!(close(lip.hits[0].position[0], 20.0), "{lip:?}");
    assert_eq!(
        (&*lip.hits[0].material, &*lip.hits[0].bone),
        ("steel", "gun")
    );
    assert!(close(lip.hits[0].normal[0], 1.0));
    assert!(look("+x:9,9").hits.is_empty());
    let top = look("top:5,1");
    assert!(close(top.hits[0].position[2], 5.0), "{top:?}");
    assert!("3d:1,2".parse::<prybar_render::Probe>().is_err());
}

#[test]
fn a_point_is_given_relative_to_its_attachment_and_bone() {
    let r = run(Measure {
        points: vec!["muzzle=20,1,4".parse().unwrap()],
        show: vec![Kind::Attachment],
        ..Measure::default()
    });
    let p = &r.points[0];
    let from = p.from_attachment.unwrap();
    assert!(close(from.offset[2], -1.0) && close(from.distance, 1.0));
    assert_eq!(p.marker.bone.as_deref(), Some("gun"));
    let local = p.marker.local.unwrap();
    assert!(close(local[0], -2.0) && close(local[1], -18.0) && close(local[2], 0.0));
    let near = p.nearest.as_ref().unwrap().distance;
    assert!(near > 0.45 && near <= 0.5, "{near}");
    assert_eq!(r.markers.len(), 1);
}
