use prybar_gltf::Alpha;
use prybar_import::Look;

use crate::texture::vmt_set;
use crate::{Result, ServiceError};

const EMPTY: &str = "\"VertexLitGeneric\"\n{\n}\n";

/// The VMT of `look`, with the paths of its base texture and normal map.
pub fn text(look: &Look, [base, bump]: [Option<String>; 2]) -> Result<String> {
    let on = |yes: bool| yes.then(|| "1".to_owned());
    let cutoff = match look.alpha {
        Alpha::Mask(c) => Some(c),
        _ => None,
    };
    let keys = [
        ("$basetexture", base),
        ("$bumpmap", bump),
        ("$alphatest", on(cutoff.is_some())),
        ("$alphatestreference", cutoff.map(|c| c.to_string())),
        ("$translucent", on(look.alpha == Alpha::Blend)),
        ("$nocull", on(look.double_sided)),
    ];
    let set = |text: String, (key, value): (&str, Option<String>)| match value {
        Some(value) => vmt_set(&text, key, Some(&value)),
        None => Ok(text),
    };
    let text = keys.into_iter().try_fold(EMPTY.to_owned(), set);
    text.map_err(|e| ServiceError::invalid("material", e))
}
