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
        let own = |f: &Option<From>| f.is_some_and(|f| f.a == j || f.b == j);
        out.iter_mut().filter(|f| own(f)).for_each(|f| *f = None);
        if let Some(to) = to {
            put.push((bone(&at, to)?, j));
        }
    }
    // Last, so that a joint may take the bone another one had.
    put.into_iter()
        .for_each(|(bone, j)| out[bone] = Some(From::one(j)));
    Ok(())
}
