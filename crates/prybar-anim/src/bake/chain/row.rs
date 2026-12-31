use prybar_scene::pose::parent;

use crate::bake::names::Names;
use crate::{spec, Error, MAX_CHAIN};

/// The bones of a chain, in order.
pub fn row(at: &str, c: &spec::Chain, names: &Names<'_>) -> Result<Vec<usize>, Error> {
    if let (Some(from), Some(to)) = (&c.from, &c.to) {
        let from = names.bone(&format!("{at}.from"), from)?;
        return between(at, from, names.bone(&format!("{at}.to"), to)?, names);
    }
    let find = |b: &String| names.bone(&format!("{at}.bones"), b);
    let bones: Vec<usize> = c.bones.iter().map(find).collect::<Result<_, _>>()?;
    let twice = |(i, b): (usize, &usize)| bones[..i].contains(b).then_some(*b);
    if let Some(b) = bones.iter().enumerate().find_map(twice) {
        let why = format!("has {:?} twice", names.bones[b].name);
        return Err(Error::spec(at, why));
    }
    Ok(bones)
}

fn between(at: &str, from: usize, to: usize, names: &Names<'_>) -> Result<Vec<usize>, Error> {
    let up = std::iter::successors(Some(to), |&i| parent(&names.bones[i], i));
    let mut bones: Vec<usize> = up.take(MAX_CHAIN + 1).collect();
    let name = |i: usize| &names.bones[i].name;
    let Some(first) = bones.iter().position(|b| *b == from).filter(|n| *n > 0) else {
        let why = format!(
            "{:?} is not above {:?} within {MAX_CHAIN} bones: list the \"bones\" instead",
            name(from),
            name(to)
        );
        return Err(Error::spec(at, why));
    };
    bones.truncate(first + 1);
    bones.reverse();
    if bones.len() > MAX_CHAIN {
        return Err(Error::spec(at, format!("has over {MAX_CHAIN} bones")));
    }
    Ok(bones)
}
