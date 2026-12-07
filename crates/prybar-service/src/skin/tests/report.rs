use super::fixtures::ir;
use super::tree::tree;
use crate::skin::report::build;
use crate::skin::{uv_template, AlphaRole, User};
use crate::texture::Place;

#[test]
fn families_slots_and_users() {
    let tmp = tempfile::tempdir().unwrap();
    let (sources, _) = tree(tmp.path());
    let r = build(&ir(), &sources, "m.mdl");
    assert_eq!(r.families, vec![vec![0, 1, 2], vec![4, 3, 2]]);
    let fams: Vec<_> = r.materials.iter().map(|m| m.families.clone()).collect();
    assert_eq!(fams, vec![vec![0], vec![0], vec![0, 1], vec![1], vec![1]]);
    let user = |choice: &str, mesh, slot| User {
        bodygroup: "body".into(),
        choice: choice.into(),
        mesh,
        slot,
    };
    assert_eq!(r.materials[3].users, vec![user("base", 1, 1)]);
    assert_eq!(r.materials[2].users, vec![user("glass_on", 0, 2)]);
    let glass = &r.materials[2];
    let tried = ["materials/models/t/glass.vmt".to_string()];
    assert_eq!(
        (&glass.vmt, glass.alpha_role, &glass.tried[..]),
        (&None, AlphaRole::Unknown, &tried[..])
    );
    assert!(r.notes.iter().any(|n| n.contains("glass")), "{:?}", r.notes);
    let mut wide = ir();
    wide.skins[0].push(3);
    let r = build(&wide, &sources, "m.mdl");
    assert_eq!(
        (r.used_slots, &r.materials[3].families),
        (vec![0, 1, 2], &vec![1])
    );
}

#[test]
fn alpha_roles_textures_and_places() {
    use AlphaRole::*;
    let tmp = tempfile::tempdir().unwrap();
    let (sources, _) = tree(tmp.path());
    let r = build(&ir(), &sources, "m.mdl");
    let roles: Vec<_> = r.materials.iter().map(|m| m.alpha_role).collect();
    assert_eq!(roles, [None, EnvmapMask, Unknown, EnvmapMask, Transparency]);
    let a = &r.materials[0];
    let params: Vec<_> = (a.textures.iter())
        .map(|t| (t.param.as_str(), t.alpha_role, t.path.as_str()))
        .collect();
    let t = |n| format!("materials/models/t/{n}.vtf");
    let (shared, a_n) = (t("shared"), t("a_n"));
    assert_eq!(
        params,
        [
            ("$basetexture", None, &*shared),
            ("$bumpmap", PhongMask, &*a_n)
        ]
    );
    let (b, vpk) = (&r.materials[1], Some(Place::GameVpk));
    assert_eq!((b.place, b.textures[0].place), (vpk, vpk));
    let (alt, facts) = (&r.materials[3], r.materials[3].textures[0].vtf.as_ref());
    assert_eq!(alt.place, Some(Place::GameFolder));
    assert_eq!(
        facts.map(|f| (f.format.as_str(), f.width)),
        Some(("DXT1", 8))
    );
}

#[test]
fn uv_template_draws_only_the_material() {
    let ir = ir();
    let fams = crate::skin::report::families(&ir);
    let px = |img: &prybar_vtf::Image, x: usize, y: usize| img.rgba[(y * 8 + x) * 4 + 3];
    let a = uv_template(&ir, &fams, 0, 8, 8);
    assert_eq!((px(&a, 0, 0), px(&a, 0, 5), px(&a, 6, 6)), (255, 255, 0));
    let glass = uv_template(&ir, &fams, 2, 8, 8);
    assert_eq!(px(&glass, 0, 5), 0, "slot 2 has no edge on the left side");
    assert_eq!(px(&glass, 4, 0), 255);
    let none = uv_template(&ir, &fams, 9, 0, 4);
    assert_eq!((none.width, none.rgba.iter().max()), (1, Some(&0)));
}
