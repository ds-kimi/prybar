use super::{made, model, parses};
use crate::model::animate::lua::fill::script;
use crate::model::animate::lua::safe::quoted;
use crate::model::animate::lua::{kind, write, Kind};

#[test]
fn entities_and_gestures() {
    let (what, once) = made("props/door.mdl", "", 0);
    assert_eq!(what, Kind::Entity);
    assert!(once.contains("function ENT:Use()") && once.contains("ENT:SpawnFunction"));
    let looping = made("props/fan.mdl", "", 1).1;
    assert!(!looping.contains("ENT:Use()") && looping.contains("play(self)"));

    let mut ir = model("player/me.mdl", "");
    assert_eq!(kind(&ir, &ir.sequences[0]), Kind::Entity);
    ir.bones[0].name = "ValveBiped.Bip01_Spine".into();
    assert_eq!(kind(&ir, &ir.sequences[0]), Kind::Gesture);
    let text = script(
        &ir,
        (&ir.sequences[0], Kind::Gesture),
        &mut Default::default(),
    )
    .1;
    assert!(text.contains("AddVCDSequenceToGestureSlot"));
    parses(&text);
}

#[test]
fn names_of_a_model_stay_inside_their_strings() {
    assert_eq!(quoted("a\"b\\\n{"), "a\\034b\\092\\010\\123");
    let mut ir = model("x\"\n.mdl", "ACT_VM_RELOAD\nos.exit()");
    ir.sequences[0].name = "\"]] {MODEL}\nos.exit()".into();
    let of = (&ir.sequences[0], Kind::Entity);
    let mut taken = Default::default();
    let (class, text) = script(&ir, of, &mut taken);
    assert_eq!(script(&ir, of, &mut taken).0, format!("{class}_2"));
    assert!(class.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
    assert!(!text.lines().any(|l| l.starts_with("os.exit")));
    parses(&text);
}

#[test]
fn only_a_script_changed_by_hand_stays() {
    let dir = tempfile::tempdir().unwrap();
    let ir = model("props/door.mdl", "");
    let names = [ir.sequences[0].name.as_str()];
    let mut notes = Vec::new();
    let first = write(&ir, &names, (dir.path(), false), &mut notes).unwrap();
    assert_eq!(first.len(), 1);
    std::fs::write(&first[0], "mine").unwrap();
    let again = write(&ir, &names, (dir.path(), false), &mut notes).unwrap();
    assert!(again.is_empty() && notes.len() == 1);
    assert_eq!(std::fs::read(&first[0]).unwrap(), b"mine");
    write(&ir, &names, (dir.path(), true), &mut notes).unwrap();
    assert_ne!(std::fs::read(&first[0]).unwrap(), b"mine");
    // One written here and left alone follows the sequence.
    let mut looping = ir.clone();
    looping.sequences[0].flags |= 1;
    let new = write(&looping, &names, (dir.path(), false), &mut notes).unwrap();
    assert!(new == first && notes.len() == 1);
    assert_ne!(std::fs::read(&first[0]).unwrap(), b"mine");
}
