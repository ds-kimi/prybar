//! The skeletons people will bring, from the public code of each.
use glam::{DMat3, DQuat, DVec3};

use super::write::Skeleton;

/// Kimodo's 30 joints in centimetres, in a T-pose: y up, facing z.
const SOMA: &[(&str, i32, [f64; 3])] = &[
    ("Hips", -1, [0.0, 0.0, 0.0]),
    ("Spine1", 0, [0.0, 5.0, -0.1]),
    ("Spine2", 1, [0.0, 7.1, 0.0]),
    ("Chest", 2, [0.0, 7.6, -0.8]),
    ("Neck1", 3, [-0.2, 26.3, -0.6]),
    ("Neck2", 4, [0.0, 7.7, 2.3]),
    ("Head", 5, [0.0, 6.1, 2.0]),
    ("Jaw", 6, [0.0, 0.5, 3.1]),
    ("LeftEye", 6, [3.2, 5.4, 7.6]),
    ("RightEye", 6, [-3.2, 5.4, 7.6]),
    ("LeftShoulder", 3, [1.6, 23.2, 5.1]),
    ("LeftArm", 10, [14.9, 0.0, -5.5]),
    ("LeftForeArm", 11, [28.7, 0.0, 0.0]),
    ("LeftHand", 12, [27.1, 0.0, 0.0]),
    ("LeftHandThumbEnd", 13, [12.3, -3.2, 4.8]),
    ("LeftHandMiddleEnd", 13, [19.0, -0.3, 0.0]),
    ("RightShoulder", 3, [-1.4, 23.2, 5.2]),
    ("RightArm", 16, [-15.0, 0.0, -5.5]),
    ("RightForeArm", 17, [-28.7, 0.0, 0.0]),
    ("RightHand", 18, [-27.1, 0.0, 0.0]),
    ("RightHandThumbEnd", 19, [-12.3, -3.2, 4.8]),
    ("RightHandMiddleEnd", 19, [-19.0, -0.3, 0.0]),
    ("LeftLeg", 0, [10.0, -8.4, 2.6]),
    ("LeftShin", 22, [0.0, -43.2, -0.8]),
    ("LeftFoot", 23, [0.0, -42.2, -3.5]),
    ("LeftToeBase", 24, [0.0, -5.1, 13.2]),
    ("RightLeg", 0, [-10.0, -8.3, 2.6]),
    ("RightShin", 26, [0.0, -43.4, -0.8]),
    ("RightFoot", 27, [0.0, -42.1, -3.5]),
    ("RightToeBase", 28, [0.0, -5.1, 13.3]),
];

/// SprongMotion's 22, as it writes them: no pose anybody can stand in.
const SPRONG: &[(&str, i32, [f64; 3])] = &[
    ("pelvis", -1, [0.0, 0.0, 0.0]),
    ("l_hip", 0, [7.8, -6.6, 1.8]),
    ("r_hip", 0, [-8.5, -6.6, 1.8]),
    ("spine1", 0, [0.2, 13.0, 0.0]),
    ("l_knee", 1, [0.0, -39.1, 0.0]),
    ("r_knee", 2, [0.0, -38.8, 0.0]),
    ("spine2", 3, [0.0, 14.3, 0.0]),
    ("l_ankle", 4, [0.0, -42.8, 0.0]),
    ("r_ankle", 5, [0.0, -42.1, 0.0]),
    ("spine3", 6, [0.0, 5.7, 0.0]),
    ("l_foot", 7, [0.0, 0.0, 13.7]),
    ("r_foot", 8, [0.0, 0.0, 14.4]),
    ("neck", 9, [0.0, 21.9, 0.0]),
    ("l_collar", 9, [1.1, 13.2, 3.3]),
    ("r_collar", 9, [-0.6, 13.9, 3.4]),
    ("head", 12, [0.0, 0.0, 10.3]),
    ("l_shoulder", 13, [0.0, -13.3, 0.0]),
    ("r_shoulder", 14, [0.0, -12.0, 0.0]),
    ("l_elbow", 16, [0.0, -26.1, 0.0]),
    ("r_elbow", 17, [0.0, -26.5, 0.0]),
    ("l_wrist", 18, [0.0, -27.4, 0.0]),
    ("r_wrist", 19, [0.0, -26.5, 0.0]),
];

pub fn soma() -> Skeleton {
    Skeleton::new(SOMA, "ZYX")
}

pub fn sprong() -> Skeleton {
    Skeleton::new(SPRONG, "ZYX")
}

/// The 77 joints: those, a wrapper above and four per finger.
pub fn soma77() -> Skeleton {
    let mut s = soma();
    for hand in ["LeftHand", "RightHand"] {
        for finger in ["Thumb", "Index", "Middle", "Ring", "Pinky"] {
            let mut on = s.joints.iter().position(|j| j.0 == hand).unwrap();
            for n in 1..=4 {
                let far = if hand == "LeftHand" { 3.0 } else { -3.0 };
                s.joints
                    .push((format!("{hand}{finger}{n}"), Some(on), DVec3::X * far));
                on = s.joints.len() - 1;
            }
        }
    }
    s.joints
        .iter_mut()
        .for_each(|j| j.1 = Some(j.1.map_or(0, |p| p + 1)));
    s.joints.insert(0, ("Root".into(), None, DVec3::ZERO));
    s.rest.resize(s.joints.len(), DQuat::IDENTITY);
    s
}

/// The same body with every joint turned so its x runs along the bone, as
/// Kimodo writes it without `--bvh_standard_tpose`: the numbers of its own
/// `standard_t_pose_global_offsets_rots`, rounded.
pub fn along(mut s: Skeleton) -> Skeleton {
    let turn = |name: &str| -> [f64; 9] {
        match name {
            "LeftShoulder" => [0.94, 0.35, 0.0, 0.0, 0.0, -1.0, -0.35, 0.94, 0.0],
            "RightShoulder" => [0.94, 0.35, 0.0, 0.0, 0.0, 1.0, 0.35, -0.94, 0.0],
            "LeftLeg" | "LeftShin" => [0.0, 0.0, 1.0, -1.0, 0.05, 0.0, -0.05, -1.0, 0.0],
            "RightLeg" | "RightShin" => [0.0, 0.0, 1.0, 1.0, -0.05, 0.0, 0.05, 1.0, 0.0],
            "LeftFoot" | "LeftToeBase" => [0.0, 0.0, 1.0, -0.36, -0.93, 0.0, 0.93, -0.36, 0.0],
            "RightFoot" | "RightToeBase" => [0.0, 0.0, 1.0, 0.36, 0.93, 0.0, -0.93, 0.36, 0.0],
            "Neck1" | "Neck2" => [0.0, 0.0, 1.0, 0.96, -0.29, 0.0, 0.29, 0.96, 0.0],
            "Head" => [0.0, 0.0, 1.0, 0.99, 0.12, 0.0, -0.12, 0.99, 0.0],
            n if n.starts_with("LeftHand") => [1.0, 0.0, 0.0, 0.0, -0.17, -0.99, 0.0, 0.99, -0.17],
            n if n.starts_with("RightHand") => [1.0, 0.0, 0.0, 0.0, 0.17, 0.99, 0.0, -0.99, 0.17],
            n if n.starts_with("Left") => [1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 1.0, 0.0],
            n if n.starts_with("Right") => [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, -1.0, 0.0],
            "Root" => [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            _ => [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0],
        }
    };
    for (j, rest) in s.joints.iter().zip(&mut s.rest) {
        let rows = DMat3::from_cols_array(&turn(&j.0));
        *rest = DQuat::from_mat3(&rows.transpose()).normalize();
    }
    for i in 0..s.joints.len() {
        if let Some(p) = s.joints[i].1 {
            s.joints[i].2 = s.rest[p].inverse() * s.joints[i].2;
        }
    }
    s
}
