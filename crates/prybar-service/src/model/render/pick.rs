use crate::{Result, ServiceError};
use prybar_mdl::ir::ModelIr;
use prybar_render::Pick;

/// Body group picks (`part=choice`, each side a name or an index) and
/// the skin family and LOD as the renderer wants them. Anything the
/// model lacks is a usage error naming what it does have.
pub fn pick(ir: &ModelIr, groups: &[String], skin: usize, lod: usize) -> Result<Pick> {
    let mut body = vec![0; ir.body_parts.len()];
    for g in groups {
        let (part, choice) = g
            .split_once('=')
            .ok_or_else(|| usage(format!("bodygroup `{g}`: expected `<part>=<choice>`")))?;
        let i = find(
            part,
            ir.body_parts.iter().map(|p| p.name.as_str()),
            "body group",
        )?;
        let names = ir.body_parts[i].models.iter().map(|m| m.name.as_str());
        body[i] = find(choice, names, &format!("choice of `{part}`"))?;
    }
    Ok(Pick { body, skin, lod })
}

/// Sequence by name (any case) or index; `None` keeps the bind pose.
pub fn sequence(ir: &ModelIr, arg: Option<&str>) -> Result<Option<usize>> {
    let Some(arg) = arg else { return Ok(None) };
    let names = ir.sequences.iter().map(|s| s.name.as_str());
    find(arg, names, "sequence").map(Some)
}

fn usage(m: String) -> ServiceError {
    ServiceError::Usage(m)
}

/// Index of `what` among `names`: an exact name first, then any case,
/// then a plain number in range.
fn find<'a>(what: &str, names: impl Iterator<Item = &'a str> + Clone, kind: &str) -> Result<usize> {
    let by_name = names
        .clone()
        .position(|n| n == what)
        .or_else(|| names.clone().position(|n| n.eq_ignore_ascii_case(what)));
    let count = names.clone().count();
    if let Some(i) = by_name.or_else(|| what.parse().ok().filter(|&i| i < count)) {
        return Ok(i);
    }
    let all: Vec<_> = names.take(12).collect();
    Err(usage(format!(
        "{kind} `{what}` not found; the model has {count}: {}",
        all.join(", ")
    )))
}
