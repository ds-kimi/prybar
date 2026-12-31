use glam::DVec3;

use super::row::row;
use super::{Chain, Pin};
use crate::bake::names::{Names, Space};
use crate::bake::plan::inside;
use crate::bake::reach::Limb;
use crate::{spec, Error, Spec};

/// `sv_gravity` as every Source game starts with it.
const GRAVITY: f64 = 600.0;
/// Swings per second at a stiffness of 1.
const STIFF: f64 = 8.0;
const BLEND: f64 = 0.1;

/// The chains of a spec, none of which shares a bone with another or with
/// one of `limbs`.
pub fn all(
    spec: &Spec,
    names: &Names<'_>,
    limbs: &[Limb],
    seconds: f64,
) -> Result<Vec<Chain>, Error> {
    let mut out: Vec<Chain> = Vec::new();
    for (i, c) in spec.chain.iter().enumerate() {
        let at = format!("chain[{i}]");
        let bones = row(&at, c, names)?;
        let limbs = limbs.iter().map(|l| &l.members);
        let taken = out.iter().map(|c| &c.bones).chain(limbs).flatten();
        free(&at, &bones, taken, names)?;
        let spring = c.stiffness * STIFF;
        let fall = if spring > 0.0 { 0.0 } else { 1.0 };
        out.push(Chain {
            pins: pins(&at, c, &bones, names, seconds)?,
            bones,
            fall: c.gravity.unwrap_or(fall) * GRAVITY,
            spring,
            drag: 0.3 + 12.0 * c.damping.unwrap_or(0.1) + 2.0 * spring,
            floor: c.floor.unwrap_or(f64::NEG_INFINITY),
            rests: c.start == spec::Start::Rest,
        });
    }
    Ok(out)
}

/// No bone may be moved by two rows.
fn free<'a>(
    at: &str,
    bones: &[usize],
    mut taken: impl Iterator<Item = &'a usize>,
    names: &Names<'_>,
) -> Result<(), Error> {
    let Some(b) = taken.find(|b| bones.contains(b)) else {
        return Ok(());
    };
    let name = &names.bones[*b].name;
    let why = format!("{name:?} is also bent by a \"reach\" or another chain");
    Err(Error::spec(at, why))
}

fn pins(
    at: &str,
    c: &spec::Chain,
    bones: &[usize],
    names: &Names<'_>,
    seconds: f64,
) -> Result<Vec<Pin>, Error> {
    let first = spec::Pin {
        bone: names.bones[bones[0]].name.clone(),
        ..spec::Pin::default()
    };
    let first = [first];
    let pins = c.pins.as_deref().unwrap_or(&first);
    let one =
        |(n, p): (usize, &spec::Pin)| pin(&format!("{at}.pins[{n}]"), p, bones, names, seconds);
    pins.iter().enumerate().map(one).collect()
}

fn pin(
    at: &str,
    p: &spec::Pin,
    bones: &[usize],
    names: &Names<'_>,
    seconds: f64,
) -> Result<Pin, Error> {
    let bone = names.bone(&format!("{at}.bone"), &p.bone)?;
    let on = bones.iter().position(|b| *b == bone);
    let on = on.ok_or_else(|| Error::spec(at, format!("{:?} is not in this chain", p.bone)))?;
    let to = p.to.as_ref().map(|t| names.space(&format!("{at}.to"), t));
    let to = to.transpose()?;
    if to == Some(Space::Parent) || matches!(to, Some(Space::Bone(b)) if bones.contains(&b)) {
        let why = "holds it with the chain itself: \"to\" is another bone, or \"model\"";
        return Err(Error::spec(at, why));
    }
    let till = p.till.map(|t| inside(&format!("{at}.till"), t, seconds));
    let till = till.transpose()?.filter(|t| *t < seconds);
    Ok(Pin {
        on,
        to,
        at: p.at.map(DVec3::from_array),
        from: inside(&format!("{at}.from"), p.from.unwrap_or(0.0), seconds)?,
        till: till.unwrap_or(f64::INFINITY),
        blend: p.blend.unwrap_or(BLEND),
    })
}
