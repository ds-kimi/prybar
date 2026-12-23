use crate::guard;
use crate::params::ImportArgs;
use prybar_service::import::ImportOptions;
use prybar_service::{Result, ServiceError};

const MAX_INPUTS: usize = 64;

pub(super) fn options(a: &ImportArgs) -> Result<ImportOptions> {
    paths(a)?;
    guard::confirmed("overwrite", a.overwrite, a.confirm)?;
    let (units, up) = a.units_and_up()?;
    Ok(ImportOptions {
        out: guard::absolute("out", &a.out)?,
        recursive: a.recursive,
        flat: a.flat,
        game: a.game.clone(),
        compile: a.compile,
        like: a.like.clone(),
        name: a.name.clone(),
        units,
        up,
        scale: a.scale,
        fps: a.fps,
        overwrite: a.overwrite,
        no_materials: !a.materials,
        cancel: None,
    })
}

fn paths(a: &ImportArgs) -> Result<()> {
    if a.inputs.is_empty() || a.inputs.len() > MAX_INPUTS {
        return Err(ServiceError::Usage(format!(
            "inputs: expected 1 to {MAX_INPUTS} items"
        )));
    }
    for (i, input) in a.inputs.iter().enumerate() {
        guard::model_arg(&format!("inputs[{i}]"), input)?;
    }
    if let Some(like) = &a.like {
        guard::model_arg("like", like)?;
    }
    Ok(())
}
