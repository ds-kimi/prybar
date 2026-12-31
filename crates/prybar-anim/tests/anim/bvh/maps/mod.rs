mod odd;

use glam::DVec3;

use crate::bvh::known::{along, soma, soma77, sprong};
use crate::bvh::people::person;
use crate::bvh::put;

fn still(s: &crate::bvh::write::Skeleton) -> String {
    let frame = (DVec3::Y * 93.0, Vec::new());
    s.write(30.0, &[frame.clone(), frame])
}

/// No `map` for the skeletons of the motion models, in any of their rests.
#[test]
fn known_skeletons_need_no_map() {
    let pairs = [
        ("Pelvis", "Hips", "pelvis"),
        ("L_Clavicle", "LeftShoulder", "l_collar"),
        ("L_UpperArm", "LeftArm", "l_shoulder"),
        ("R_Forearm", "RightForeArm", "r_elbow"),
        ("R_Hand", "RightHand", "r_wrist"),
        ("L_Thigh", "LeftLeg", "l_hip"),
        ("L_Calf", "LeftShin", "l_knee"),
        ("R_Foot", "RightFoot", "r_ankle"),
        ("R_Toe0", "RightToeBase", "r_foot"),
        ("Head1", "Head", "head"),
        ("Spine4", "Chest", "spine3"),
    ];
    for (s, own) in [
        (soma(), 0),
        (soma77(), 0),
        (along(soma()), 0),
        (along(soma77()), 0),
        (sprong(), 1),
    ] {
        let b = put(&person(true), &still(&s), "", "").unwrap();
        let source = b.source.unwrap();
        for (bone, soma, sprong) in pairs {
            let joint = &source.bones[&format!("ValveBiped.Bip01_{bone}")];
            assert_eq!(joint, [soma, sprong][own], "{bone}");
        }
        assert!(source.still.is_empty(), "{:?}", source.still);
    }
}

/// Four bones of a back share three joints, and what has no use is told.
#[test]
fn a_back_is_spread_and_the_rest_told() {
    let source = put(&person(false), &still(&soma()), "", "")
        .unwrap()
        .source
        .unwrap();
    assert_eq!(source.bones["Bip01 Spine"], "Hips + Spine1");
    assert_eq!(source.bones["Bip01 Spine2"], "Spine2 + Chest");
    assert_eq!(source.bones["Bip01 Neck1"], "Neck1 + Neck2");
    assert_eq!(source.unused, ["Jaw", "LeftEye", "RightEye"]);
}

#[test]
fn a_map_names_what_names_do_not_tell() {
    let mut s = soma();
    s.joints[24].0 = "Peg".into();
    s.joints[13].0 = "Hook".into();
    let ir = person(true);
    let e = put(&ir, &still(&s), "", "").unwrap_err();
    assert!(
        e.contains("L_Thigh") && e.contains("map") && e.contains("Peg"),
        "{e}"
    );
    let map = ", \"map\": {\"LeftLeg\": \"ValveBiped.Bip01_L_Thigh\", \"LeftShin\": \"calf\", \
               \"Peg\": \"ValveBiped.Bip01_L_Foot\", \"head\": null}";
    let names = ", \"names\": {\"calf\": \"ValveBiped.Bip01_L_Calf\"}";
    let source = put(&ir, &still(&s), map, names).unwrap().source.unwrap();
    assert_eq!(source.bones["ValveBiped.Bip01_L_Calf"], "LeftShin");
    let left = &source.still;
    assert!(left.contains(&"ValveBiped.Bip01_Head1".into()), "{left:?}");
    assert!(left.contains(&"ValveBiped.Bip01_L_Hand".into()), "{left:?}");
    let e = put(&ir, "", ", \"map\": {}", "").unwrap_err();
    assert!(e.contains("the file ends"), "{e}");
    let e = put(&ir, &still(&s), ", \"map\": {\"LeftLeg\": \"L_Thihg\"}", "").unwrap_err();
    assert!(e.contains("base.map.LeftLeg"), "{e}");
    let e = put(&ir, &still(&s), ", \"map\": {\"LeftLg\": null}", "").unwrap_err();
    assert!(e.contains("mean \"LeftLeg\"?"), "{e}");
}
