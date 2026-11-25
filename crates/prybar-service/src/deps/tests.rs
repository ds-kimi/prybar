use super::walk::Walk;
use super::{params, sound, DepOrigin, Kind};
use crate::texture::Sources;
use prybar_mdl::ir::{Event, Material, Sequence};
use prybar_mdl::ModelIr;

/// Sounds of a model whose one sequence has `(number, name, options)`
/// events.
fn report(events: &[(i32, &str, &str)]) -> super::DepsReport {
    let event = |&(event, name, options): &(i32, &str, &str)| Event {
        event,
        name: name.into(),
        options: options.into(),
        ..Default::default()
    };
    let ir = ModelIr {
        sequences: vec![Sequence {
            events: events.iter().map(event).collect(),
            ..Default::default()
        }],
        ..Default::default()
    };
    let mut walk = Walk::default();
    sound::sounds(&mut walk, &Sources::for_model("", &[]), &ir, "models/a.mdl");
    walk.finish(Vec::new(), Vec::new())
}

#[test]
fn sound_events_become_files_or_script_names() {
    let r = report(&[
        (5004, "", "*Weapons\\Pistol\\fire1.WAV extra"),
        (0, "ae_cl_playsound", "Weapon_Pistol.Single"),
        (0, "AE_NPC_BODYDROP_HEAVY", "not/a/sound.wav"),
        (1004, "", ")sound/ambient/hum.mp3"),
        (5004, "", ""),
    ]);
    let paths: Vec<&str> = r.files.iter().map(|d| d.path.as_str()).collect();
    let want = [
        "sound/weapons/pistol/fire1.wav",
        "weapon_pistol.single",
        "sound/ambient/hum.mp3",
    ];
    assert_eq!(paths, want);
    let kinds: Vec<_> = r.files.iter().map(|d| (d.kind, d.origin)).collect();
    use {DepOrigin as O, Kind as K};
    let want = [
        (K::Sound, O::Missing),
        (K::SoundScript, O::NotAFile),
        (K::Sound, O::Missing),
    ];
    assert_eq!(kinds, want);
    assert_eq!(r.missing.len(), 2);
}

#[test]
fn texture_params_skip_runtime_names_and_follow_patches() {
    let chain = [
        "patch { include m/base insert { $bumpmap \"Models\\\\A_N\" $detail _rt_fb } }".to_owned(),
        "VertexLitGeneric { $basetexture models/a $envmap env_cubemap $iris models/a \
         $phongexponenttexture \"\" $selfillummask models/a_glow.vtf }"
            .to_owned(),
    ];
    assert_eq!(
        params::textures(&chain),
        ["models/a", "models/a_n", "models/a_glow"]
    );
}

#[test]
fn a_material_included_by_another_still_walks_its_own_textures() {
    let tmp = tempfile::tempdir().unwrap();
    let put = |rel: &str, text: &str| {
        let path = tmp.path().join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    put(
        "materials/m/a.vmt",
        "patch { include m/b replace { $basetexture m/x } }",
    );
    put("materials/m/b.vmt", "x { $basetexture m/y $bumpmap m/y_n }");
    let ir = ModelIr {
        materials: ["a", "b"]
            .map(|n| Material {
                name: n.into(),
                flags: 0,
            })
            .to_vec(),
        material_dirs: vec!["m/".into()],
        ..Default::default()
    };
    let mdl = tmp.path().join("models/x.mdl");
    let sources = Sources::for_model(&mdl.to_string_lossy(), &[]);
    let mut walk = Walk::default();
    for m in &ir.materials {
        super::material::material(&mut walk, &sources, &ir, &m.name, "models/x.mdl");
    }
    let r = walk.finish(Vec::new(), Vec::new());
    let want = [
        "materials/m/x.vtf",
        "materials/m/y.vtf",
        "materials/m/y_n.vtf",
    ];
    assert!(
        want.iter().all(|w| r.missing.iter().any(|m| m == w)),
        "{:?}",
        r.missing
    );
}
