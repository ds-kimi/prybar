use super::number::{name, time, vector, within};
use crate::spec::{Chain, Pin, Spec};
use crate::{Error, MAX_CHAIN, MAX_NUMBER, MAX_PINS};

pub fn check(spec: &Spec) -> Result<(), Error> {
    for (i, c) in spec.chain.iter().enumerate() {
        chain(&format!("chain[{i}]"), c)?;
        for (n, p) in c.pins.iter().flatten().enumerate() {
            pin(&format!("chain[{i}].pins[{n}]"), p)?;
        }
    }
    Ok(())
}

fn chain(at: &str, c: &Chain) -> Result<(), Error> {
    let fail = |why: String| Err(Error::spec(at, why));
    let ends = [&c.from, &c.to].into_iter().flatten();
    if c.bones.is_empty() != (ends.clone().count() == 2) || c.bones.len() == 1 {
        return fail("needs two or more \"bones\", or \"from\" and \"to\"".into());
    }
    if c.bones.len() > MAX_CHAIN {
        return fail(format!("has over {MAX_CHAIN} bones"));
    }
    if c.pins.iter().flatten().count() > MAX_PINS {
        return fail(format!("has over {MAX_PINS} pins"));
    }
    ends.chain(&c.bones).try_for_each(|b| name(at, b))?;
    let part = |what: &str, n: Option<f64>, min: f64, max: f64| {
        n.map_or(Ok(()), |n| within(&format!("{at}.{what}"), n, min, max))
    };
    part("gravity", c.gravity, -10.0, 10.0)?;
    part("stiffness", Some(c.stiffness), 0.0, 1.0)?;
    part("damping", c.damping, 0.0, 1.0)?;
    part("floor", c.floor, -MAX_NUMBER, MAX_NUMBER)
}

fn pin(at: &str, p: &Pin) -> Result<(), Error> {
    name(&format!("{at}.bone"), &p.bone)?;
    p.to.as_ref()
        .map_or(Ok(()), |t| name(&format!("{at}.to"), t))?;
    p.at.map_or(Ok(()), |v| vector(&format!("{at}.at"), v))?;
    if p.at.is_some() && p.to.is_none() {
        let why = "\"at\" is a place on something: give \"to\" (a bone, or \"model\")";
        return Err(Error::spec(at, why));
    }
    for (what, t) in [("from", p.from), ("till", p.till), ("blend", p.blend)] {
        t.map_or(Ok(()), |t| time(&format!("{at}.{what}"), t))?;
    }
    if p.till.is_some_and(|till| till <= p.from.unwrap_or(0.0)) {
        return Err(Error::spec(at, "lets go before it holds"));
    }
    Ok(())
}
