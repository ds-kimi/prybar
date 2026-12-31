use glam::{DVec3, Vec3};

use crate::bvh::known::soma;
use crate::bvh::people::{person, stands};
use crate::bvh::write::Frame;
use crate::bvh::{direction, put};

/// Lower toes than ankles are a foot that stands, however little.
#[test]
fn a_flat_foot_is_not_set_right() {
    let mut s = soma();
    for i in [25, 29] {
        s.joints[i].2 = DVec3::new(0.0, -2.3, 13.0);
    }
    let frame: Frame = (DVec3::Y * 93.0, Vec::new());
    let ir = person(true);
    let b = put(&ir, &s.write(30.0, &[frame.clone(), frame]), "", "").unwrap();
    let foot: Vec3 = direction(&ir, &b, 0, ["L Foot", "L Toe0"]);
    let own = (stands("L Toe0") - stands("L Foot")).normalize();
    assert!(foot.distance(own) < 0.02, "{foot}");
}
