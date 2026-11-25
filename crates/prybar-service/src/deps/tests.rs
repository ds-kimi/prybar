use super::walk::Walk;
use super::{params, sound, DepOrigin, Kind};
use crate::texture::Sources;
use prybar_mdl::ir::{Event, Sequence};
use prybar_mdl::ModelIr;

fn event(event: i32, name: &str, options: &str) -> Event {
    Event {
        event,
        name: name.into(),
        options: options.into(),
        ..Default::default()
    }
}

fn report(events: Vec<Event>) -> super::DepsReport {
    let ir = ModelIr {
        sequences: vec![Sequence {
            events,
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
    let r = report(vec![
        event(5004, "", "*Weapons\\Pistol\\fire1.WAV extra"),
        event(0, "ae_cl_playsound", "Weapon_Pistol.Single"),
        event(0, "AE_NPC_BODYDROP_HEAVY", "not/a/sound.wav"),
        event(1004, "", ")sound/ambient/hum.mp3"),
        event(5004, "", ""),
    ]);
    let paths: Vec<&str> = r.files.iter().map(|d| d.path.as_str()).collect();
    let want = [
        "sound/weapons/pistol/fire1.wav",
        "Weapon_Pistol.Single",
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
