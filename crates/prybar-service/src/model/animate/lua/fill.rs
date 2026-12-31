use super::safe::{class, plain, quoted, unique};
use super::Kind;
use prybar_mdl::ir::{ModelIr, Sequence};
use std::collections::HashSet;

/// Activities the game's own reload understands.
const RELOADS: [&str; 3] = [
    "ACT_VM_RELOAD",
    "ACT_VM_RELOAD_EMPTY",
    "ACT_VM_RELOAD_SILENCED",
];

/// The class name and the script for `seq` of `ir`. Names come from a model
/// file: in code they are escaped, elsewhere cut to safe letters.
pub fn script(
    ir: &ModelIr,
    (seq, kind): (&Sequence, Kind),
    taken: &mut HashSet<String>,
) -> (String, String) {
    let model = ir.name.replace('\\', "/");
    let file = model.rsplit('/').next().unwrap_or(&model);
    let named = format!("{}_{}", file.trim_end_matches(".mdl"), seq.name);
    let class = unique(class(&named), taken);
    let template = match kind {
        Kind::Weapon => include_str!("weapon.lua")
            .replace("{HANDS}", &file.starts_with("c_").to_string())
            .replace("{HOOK}\n", &hook(seq)),
        Kind::Gesture => include_str!("gesture.lua").to_owned(),
        Kind::Entity => entity(seq.flags & 1 != 0),
    };
    let model = quoted(&format!("models/{model}"));
    let text = template
        .replace("{CLASS}", &class)
        .replace("{TITLE}", &plain(&class))
        .replace("{NAME}", &plain(&seq.name))
        .replace("{MODEL}", &model)
        .replace("{SEQUENCE}", &quoted(&seq.name));
    (class, text)
}

fn hook(seq: &Sequence) -> String {
    let act = seq.activity_name.as_str();
    if let Some(reload) = RELOADS.iter().find(|r| **r == act) {
        return include_str!("hook_reload.lua").replace("{ACT}", reload);
    }
    let body = match act {
        "ACT_VM_DRAW" => include_str!("hook_draw.lua"),
        "ACT_VM_PRIMARYATTACK" => include_str!("hook_attack.lua"),
        _ => include_str!("hook_other.lua"),
    };
    format!("{}\n{body}", include_str!("hook_play.lua"))
}

/// A loop starts with the entity, anything else when it is used.
fn entity(looping: bool) -> String {
    let (when, start, on_use) = if looping {
        ("all the time", "        play(self)", "")
    } else {
        let start = "        self:SetUseType(SIMPLE_USE)";
        let on_use = "\n    function ENT:Use()\n        play(self)\n    end\n";
        ("when a player uses it", start, on_use)
    };
    include_str!("entity.lua")
        .replace("{WHEN}", when)
        .replace("{START}", start)
        .replace("{USE}", on_use)
}
