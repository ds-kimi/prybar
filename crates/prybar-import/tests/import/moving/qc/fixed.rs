use prybar_testkit::models::living;

use super::odd::folder;
use crate::moving::folder::over;

/// studiomdl turns the meshes of a static prop, so what is written for
/// one is not what is written for another model.
#[test]
fn the_qc_says_whether_it_is_a_static_prop() {
    let mesh = |more: &str| {
        let qc = format!("$modelname a.mdl\n{more}$body body a.smd\n");
        let (import, out) = over(&living(), "x.qc", &mut folder(&[("x.qc", &qc)]));
        assert_eq!(import.ir.flags & 0x10 != 0, !more.is_empty());
        let smd = out.into_iter().find(|f| f.0 == "a.smd").unwrap().1;
        String::from_utf8(smd).unwrap()
    };
    let corner = |smd: String| {
        let line = smd.split("triangles\n").nth(1).unwrap().lines().nth(1);
        let words = line.unwrap().split_whitespace().skip(1).take(3);
        words.map(|w| w.parse().unwrap()).collect::<Vec<f32>>()
    };
    let (plain, fixed) = (corner(mesh("")), corner(mesh("$staticprop\n")));
    assert_eq!(fixed, [plain[1], 0.0 - plain[0], plain[2]]);
}
