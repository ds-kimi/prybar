use super::{NewBone, Take};
use crate::{Error, MAX_CHAIN, MAX_NAME, MAX_NUMBER};

/// What can be told wrong without the model.
pub fn check(at: &str, b: &NewBone) -> Result<(), Error> {
    let fail = |what: &str, why: &str| Err(Error::spec(format!("{at}{what}"), why));
    let plain = !b.name.contains(|c: char| c.is_control() || c == '"');
    let mut words = ["model", "parent"].iter();
    let word = words.any(|w| b.name.eq_ignore_ascii_case(w));
    if b.name.trim().is_empty() || b.name.len() > MAX_NAME || !plain || word {
        let why = "is no name for a bone (quotes, \"model\" and \"parent\" cannot be used)";
        return fail(".name", why);
    }
    if b.chain.is_some_and(|n| !(2..=MAX_CHAIN).contains(&n)) {
        return fail(".chain", &format!("is 2 to {MAX_CHAIN} bones"));
    }
    let ways = [b.pivot.is_some(), !b.edge.is_empty(), b.chain.is_some()];
    if ways.iter().filter(|w| **w).count() > 1 || (b.axis.is_some() && b.chain.is_none()) {
        let why = "give one of \"pivot\", \"edge\" and \"chain\"; \"axis\" goes with \"chain\"";
        return fail("", why);
    }
    numbers(b).or_else(|why| fail("", &why))?;
    match b.take.iter().position(|t| *t == Take::default()) {
        Some(i) => fail(&format!(".take[{i}]"), "names nothing"),
        None => Ok(()),
    }
}

fn numbers(b: &NewBone) -> Result<(), String> {
    let corners = b.take.iter().flat_map(|t| t.within.iter().flatten());
    let axes = b.edge.iter().chain(&b.axis).map(|a| a.0);
    let all = corners.chain(&b.pivot).copied();
    let mut all = all.chain(axes.clone().map(|a| a.to_array())).flatten();
    if all.any(|n| n.is_nan() || n.abs() > MAX_NUMBER) {
        return Err(format!("has a number over {MAX_NUMBER}"));
    }
    match axes.into_iter().any(|a| a.length() < 1e-6) {
        true => Err("has an axis without a direction".into()),
        false => Ok(()),
    }
}
