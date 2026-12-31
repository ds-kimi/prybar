use std::fmt::Write;

use super::read::Motion;
use super::skeleton::JOINTS;
use super::FPS;

/// A BVH file is in centimetres by custom.
const SCALE: f64 = 100.0;

pub fn write(m: &Motion) -> String {
    let mut s = String::from("HIERARCHY\n");
    let mut open: Vec<usize> = Vec::new();
    for (i, (name, parent, at)) in JOINTS.iter().enumerate() {
        while open.last().copied() != *parent {
            open.pop();
            s.push_str("}\n");
        }
        let (kind, moves) = match parent {
            None => ("ROOT", "6 Xposition Yposition Zposition"),
            Some(_) => ("JOINT", "3"),
        };
        let [x, y, z] = at.map(|v| v * SCALE);
        let _ = writeln!(s, "{kind} {name}\n{{\nOFFSET {x:.4} {y:.4} {z:.4}");
        let _ = writeln!(s, "CHANNELS {moves} Zrotation Xrotation Yrotation");
        if !JOINTS.iter().any(|j| j.1 == Some(i)) {
            s.push_str("End Site\n{\nOFFSET 0 1 0\n}\n");
        }
        open.push(i);
    }
    s.push_str(&"}\n".repeat(open.len()));
    frames(&mut s, m);
    s
}

fn frames(s: &mut String, m: &Motion) {
    let _ = writeln!(
        s,
        "MOTION\nFrames: {}\nFrame Time: {:.6}",
        m.root.len(),
        1.0 / FPS
    );
    for (root, turns) in m.root.iter().zip(m.turns.chunks(JOINTS.len())) {
        let [x, y, z] = root.map(|v| f64::from(v) * SCALE);
        let _ = write!(s, "{x:.4} {y:.4} {z:.4}");
        for q in turns {
            let [z, x, y] = angles(q.map(f64::from));
            let _ = write!(s, " {z:.4} {x:.4} {y:.4}");
        }
        s.push('\n');
    }
}

/// Degrees about z, x and y of a turn given as x y z w: about y first, in
/// the axes of the parent, as the order of the channels says.
pub(super) fn angles(q: [f64; 4]) -> [f64; 3] {
    let long = q.iter().map(|v| v * v).sum::<f64>().sqrt();
    if long < 1e-6 {
        return [0.0; 3];
    }
    let [x, y, z, w] = q.map(|v| v / long);
    let up = (2.0 * (x * w + y * z)).clamp(-1.0, 1.0);
    // Straight up or down z and y turn about the same line.
    let (about_z, about_y) = match up.abs() < 0.999_999 {
        true => (
            (2.0 * (z * w - x * y)).atan2(1.0 - 2.0 * (x * x + z * z)),
            (2.0 * (y * w - x * z)).atan2(1.0 - 2.0 * (x * x + y * y)),
        ),
        false => (
            (2.0 * (z * w + x * y)).atan2(1.0 - 2.0 * (y * y + z * z)),
            0.0,
        ),
    };
    [about_z, up.asin(), about_y].map(f64::to_degrees)
}
