use serde::Serialize;

/// What a bone probably is on a body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Pelvis,
    Spine,
    Neck,
    Head,
    Clavicle,
    UpperArm,
    Forearm,
    Hand,
    Finger,
    Thigh,
    Calf,
    Foot,
    Toe,
    Tail,
    /// Shares the turn of a limb so the skin does not wring.
    Twist,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Left,
    Right,
}

/// Parts of names, the more telling first: a finger bone may also say
/// which hand it is on. A word with `=` must be a whole one.
const WORDS: &[(Role, &[&str])] = &[
    (Role::Twist, &["twist", "ulna"]),
    (
        Role::Finger,
        &["finger", "thumb", "pinky", "=index", "=middle", "=ring"],
    ),
    (Role::Toe, &["=toe"]),
    (Role::Forearm, &["forearm", "lowerarm", "elbow"]),
    (Role::UpperArm, &["upperarm", "uparm", "bicep"]),
    (Role::Clavicle, &["clavicle", "collar", "shoulder"]),
    (Role::Hand, &["=hand", "=palm", "=wrist"]),
    (Role::Calf, &["=calf", "=shin", "lowerleg", "=knee"]),
    (Role::Thigh, &["thigh", "upleg", "upperleg", "=hip"]),
    (Role::Foot, &["=foot", "ankle"]),
    (Role::Pelvis, &["pelvis", "=hips"]),
    (Role::Neck, &["=neck"]),
    (Role::Head, &["=head"]),
    (Role::Spine, &["spine", "=chest"]),
    (Role::Tail, &["=tail"]),
];

/// Joints that, without children, are Valve's helpers for the skin there.
const HELPERS: &[&str] = &["wrist", "elbow", "bicep", "shoulder"];

/// Reads `ValveBiped.Bip01_L_Hand`, `Bip01 L Hand`, `bip_hand_L`,
/// `LeftHand` and the like. `leaf`: it has no children.
pub fn read(name: &str, leaf: bool) -> (Option<Role>, Option<Side>) {
    let mut words = words(name);
    let mut side = None;
    words.retain(|w| {
        let this = match w.as_str() {
            "l" | "left" | "lft" => Side::Left,
            "r" | "right" | "rt" => Side::Right,
            _ => return true,
        };
        side = Some(this);
        false
    });
    // `Upper Arm` is one word to us, but no more than two are.
    let pairs = words.windows(2).map(|w| w.concat());
    let words: Vec<String> = words.iter().cloned().chain(pairs).collect();
    let has = |w: &&str| match w.strip_prefix('=') {
        Some(whole) => words.iter().any(|x| x == whole),
        None => words.iter().any(|x| x.starts_with(w) || x.ends_with(w)),
    };
    let role = WORDS.iter().find(|(_, any)| any.iter().any(&has));
    match role.map(|r| r.0) {
        Some(_) if leaf && HELPERS.iter().any(has) => (Some(Role::Twist), side),
        role => (role, side),
    }
}

/// `Bip01 L ForeTwist1` as bip, l, fore, twist: split at case, digits
/// and signs.
fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut before = ' ';
    for c in name.chars() {
        let starts = !before.is_alphabetic() || (c.is_uppercase() && before.is_lowercase());
        if c.is_alphabetic() {
            if starts {
                out.push(String::new());
            }
            if let Some(word) = out.last_mut() {
                word.extend(c.to_lowercase());
            }
        }
        before = c;
    }
    out
}
