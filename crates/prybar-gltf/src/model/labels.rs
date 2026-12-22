use prybar_mdl::ir::ModelIr;

/// Names of body part `pi` and its choice `mi`; an unnamed one goes by
/// its index.
pub fn labels(ir: &ModelIr, (pi, mi): (usize, usize)) -> (String, String) {
    let label = |s: Option<&String>, i: usize| {
        let named = s.filter(|s| !s.is_empty()).cloned();
        named.unwrap_or_else(|| i.to_string())
    };
    let part = ir.body_parts.get(pi);
    let model = part.and_then(|p| p.models.get(mi));
    (
        label(part.map(|p| &p.name), pi),
        label(model.map(|m| &m.name), mi),
    )
}
