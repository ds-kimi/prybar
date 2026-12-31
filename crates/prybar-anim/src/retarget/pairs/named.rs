use std::collections::BTreeMap;

use super::From;
use crate::bvh::Bvh;
use crate::spec::hint;
use crate::Error;

/// Puts what the spec says over it: a joint and its bone, or nothing.
pub fn named(
    out: &mut [Option<From>],
    bvh: &Bvh,
    map: &BTreeMap<String, Option<String>>,
    bone: impl Fn(&str, &str) -> Result<usize, Error>,
) -> Result<(), Error> {
    let mut put = Vec::new();
    for (joint, to) in map {
        let at = format!("base.map.{joint}");
        let known = || bvh.joints.iter().map(|j| j.name.as_str());
        let j = known().position(|n| n.eq_ignore_ascii_case(joint));
        let missing = || format!("the file has no joint {joint:?}.{}", hint(joint, known()));
        let j = j.ok_or_else(|| Error::spec(&at, missing()))?;
        out.iter_mut()
            .for_each(|f| *f = f.and_then(|f| without(f, j, to.is_some())));
        if let Some(to) = to {
            put.push((bone(&at, to)?, j));
        }
    }
    // Last, so that a joint may take the bone another one had.
    put.into_iter()
        .for_each(|(bone, j)| out[bone] = Some(From::one(j)));
    Ok(())
}

/// What still moves a bone when joint `j` `moves` another one, or none
/// at all. A bone between two joints keeps what is left of them.
fn without(f: From, j: usize, moves: bool) -> Option<From> {
    match (f.a == j, f.b == j) {
        (true, true) => None,
        (true, false) if !moves => Some(From::one(f.b)),
        (false, true) if !moves => Some(From::one(f.a)),
        _ => Some(f),
    }
}
