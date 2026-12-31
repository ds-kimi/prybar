/// A joint: its name, the one above, and where it is from that, in metres.
pub type Joint = (&'static str, Option<usize>, [f64; 3]);

/// The 30 joints of Kimodo's SOMA models, parents first and branch by
/// branch, as in `scripts/export_bvh.py` of kimodo.cpp (Apache-2.0,
/// LocalAI): a T-pose, y up, facing z.
#[rustfmt::skip]
pub const JOINTS: [Joint; 30] = [
    ("Hips", None, [0.0, 0.0, 0.0]),
    ("Spine1", Some(0), [-0.000137, 0.050038, -0.000537]),
    ("Spine2", Some(1), [0.0, 0.071253, -0.000298]),
    ("Chest", Some(2), [0.0, 0.075501, -0.00816]),
    ("Neck1", Some(3), [-0.001817, 0.263113, -0.005533]),
    ("Neck2", Some(4), [0.0, 0.077094, 0.023026]),
    ("Head", Some(5), [0.0, 0.061289, 0.019537]),
    ("Jaw", Some(6), [2.6e-05, 0.004756, 0.030949]),
    ("LeftEye", Some(6), [0.032064, 0.053802, 0.075869]),
    ("RightEye", Some(6), [-0.032224, 0.053619, 0.075582]),
    ("LeftShoulder", Some(3), [0.016217, 0.232372, 0.051134]),
    ("LeftArm", Some(10), [0.149198, 0.0, -0.055023]),
    ("LeftForeArm", Some(11), [0.287393, 0.0, -2.6e-05]),
    ("LeftHand", Some(12), [0.27094, 0.0, 2.6e-05]),
    ("LeftHandThumbEnd", Some(13), [0.122686, -0.032202, 0.048331]),
    ("LeftHandMiddleEnd", Some(13), [0.19012, -0.003129, -0.00034]),
    ("RightShoulder", Some(3), [-0.013801, 0.231803, 0.052142]),
    ("RightArm", Some(16), [-0.150372, 0.0, -0.055456]),
    ("RightForeArm", Some(17), [-0.287366, 0.0, -2.6e-05]),
    ("RightHand", Some(18), [-0.271336, 0.0, 2.6e-05]),
    ("RightHandThumbEnd", Some(19), [-0.122642, -0.032115, 0.04804]),
    ("RightHandMiddleEnd", Some(19), [-0.190006, -0.003066, -0.000316]),
    ("LeftLeg", Some(0), [0.100432, -0.084345, 0.025957]),
    ("LeftShin", Some(22), [0.0, -0.432218, -0.008029]),
    ("LeftFoot", Some(23), [0.0, -0.421551, -0.034815]),
    ("LeftToeBase", Some(24), [0.0, -0.050595, 0.132315]),
    ("RightLeg", Some(0), [-0.100473, -0.082953, 0.026203]),
    ("RightShin", Some(26), [0.0, -0.433622, -0.008056]),
    ("RightFoot", Some(27), [0.0, -0.421174, -0.034784]),
    ("RightToeBase", Some(28), [0.0, -0.050796, 0.132842]),
];
