use proptest::prelude::*;
use prybar_anim::Bvh;

use super::known::soma;
use super::people::person;
use super::put;
use crate::model::model;

fn file() -> String {
    let frame = (glam::DVec3::Y * 93.0, Vec::new());
    soma().write(30.0, &[frame.clone(), frame])
}

#[test]
fn a_broken_file_says_where() {
    let good = file();
    let long = "JOINT a\n{\n".repeat(600);
    let cases = [
        (
            good.replacen("HIERARCHY", "{\"v\": 1}", 1),
            "line 1: this is no BVH",
        ),
        (good.replacen("Frames: 2", "Frames: 3", 1), "the file ends"),
        (good.replacen("0 93 0", "0 93 0 0", 1), "more numbers"),
        (good.replacen("Frames: 2", "Frames: 0", 1), "no frames"),
        (good.replacen("0 93 0", "0 nan 0", 1), "a number is broken"),
        (good.replacen("0 93 0", "0 1e30 0", 1), "too large"),
        (
            good.replacen("CHANNELS 3 Z", "CHANNELS 4 Z", 1),
            "CHANNELS needs",
        ),
        (good.replacen("Zrotation", "Wrotation", 1), "CHANNELS needs"),
        (good.replacen("MOTION", "}\nMOTION", 1), "does not belong"),
        (
            format!("HIERARCHY\nROOT a\n{{\n{long}"),
            "more than 512 joints",
        ),
    ];
    for (text, want) in cases {
        let e = Bvh::parse(text.as_bytes()).unwrap_err().to_string();
        assert!(e.contains(want), "{want}: {e}");
    }
}

#[test]
fn what_cannot_be_put_together_is_refused() {
    let e = put(&model(), &file(), "", "").unwrap_err();
    assert!(e.contains("two legs"), "{e}");
    let e = put(&person(true), &file(), ", \"frame\": 3", "").unwrap_err();
    assert!(e.contains("from and till"), "{e}");
    // Lies on its back when nothing is turned.
    let mut lies = soma();
    for j in &mut lies.joints[1..4] {
        j.2 = glam::DVec3::new(0.0, 0.0, -20.0);
    }
    let text = lies.write(30.0, &[(glam::DVec3::Y, Vec::new())]);
    let e = put(&person(true), &text, "", ", \"seconds\": 1").unwrap_err();
    assert!(e.contains("T-pose"), "{e}");
}

proptest! {
    #[test]
    fn any_numbers_give_a_pose_or_an_error(
        swaps in prop::collection::vec((0usize..400, -1e6f64..1e6), 1..6),
    ) {
        let text = file();
        let mut words: Vec<String> = text.split(' ').map(Into::into).collect();
        for (at, n) in swaps {
            let i = at * 7 % words.len();
            if words[i].parse::<f64>().is_ok() {
                words[i] = n.to_string();
            }
        }
        if let Ok(b) = put(&person(true), &words.join(" "), "", "") {
            let all = b.frames.iter().flatten();
            let mut all = all.flat_map(|p| p.position.into_iter().chain(p.quat));
            prop_assert!(all.all(f32::is_finite));
        }
    }
}
