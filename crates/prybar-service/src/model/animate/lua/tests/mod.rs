mod more;

use super::fill::script;
use super::{kind, Kind};
use prybar_mdl::ModelIr;

fn model(name: &str, activity: &str) -> ModelIr {
    let mut ir = prybar_testkit::models::animated();
    ir.name = name.into();
    ir.sequences[0].activity_name = activity.into();
    ir
}

/// The script of the first sequence, checked by LuaJIT where there is one.
fn made(name: &str, activity: &str, flags: i32) -> (Kind, String) {
    let mut ir = model(name, activity);
    ir.sequences[0].flags = flags;
    let kind = kind(&ir, &ir.sequences[0]);
    let text = script(&ir, (&ir.sequences[0], kind), &mut Default::default()).1;
    assert!(!text.contains('{'), "{text}");
    parses(&text);
    (kind, text)
}

fn parses(text: &str) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("example.lua");
    std::fs::write(&file, text).unwrap();
    let load = "assert(loadfile(arg[1]))";
    let check = dir.path().join("check.lua");
    std::fs::write(&check, load).unwrap();
    let run = std::process::Command::new("luajit")
        .args([&check, &file])
        .output();
    if let Ok(run) = run {
        let why = String::from_utf8_lossy(&run.stderr).into_owned();
        assert!(run.status.success(), "{why}\n{text}");
    }
}

#[test]
fn weapons_hook_by_activity() {
    let (kind, text) = made("weapons/v_x.mdl", "ACT_VM_RELOAD", 0);
    assert_eq!(kind, Kind::Weapon);
    assert!(text.contains("self:DefaultReload(ACT_VM_RELOAD)"));
    for (act, hook) in [
        ("ACT_VM_DRAW", "SWEP:Deploy()"),
        ("ACT_VM_PRIMARYATTACK", "SWEP:PrimaryAttack()"),
        ("", "SWEP:SecondaryAttack()"),
    ] {
        let text = made("weapons/v_x.mdl", act, 0).1;
        assert!(text.contains(hook) && text.contains("SequenceDuration"));
    }
}
