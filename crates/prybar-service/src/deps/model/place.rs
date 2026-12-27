use crate::source::{Batch, Origin};
use crate::texture::{normalize, tree_root};
use crate::{Result, ServiceError};
use prybar_mdl::ModelIr;
use std::path::Path;

/// The model without its geometry and frames, which name no file and are
/// most of the work of a full load.
pub fn read(origin: Origin, stem: &str) -> Result<ModelIr> {
    let name = format!("{stem}.mdl");
    let mdl = origin.get(stem, ".mdl")?;
    let mdl = mdl.ok_or_else(|| ServiceError::NotFound(name.clone()))?;
    prybar_mdl::parse(&mdl).map_err(|e| ServiceError::invalid(name, e))
}

/// The path the game loads the model by: below the folder that holds
/// `models/`, the package entry, or (for a model outside any tree) the
/// name the model stores for itself.
pub fn game_path(batch: &Batch, stem: &str, ir: &ModelIr) -> String {
    let file = format!("{stem}.mdl");
    if batch.package.is_some() {
        return normalize(&file);
    }
    let disk = Path::new(&file);
    let rel = tree_root(disk).and_then(|r| disk.strip_prefix(r).ok().map(Path::to_path_buf));
    if let Some(rel) = rel {
        return normalize(&rel.to_string_lossy());
    }
    let own = Path::new(&file).file_name().map(|n| n.to_string_lossy());
    let name = match normalize(&ir.name) {
        n if n.is_empty() => normalize(&own.unwrap_or_default()),
        n => n,
    };
    let name = name.strip_prefix("models/").unwrap_or(&name).to_owned();
    match name.ends_with(".mdl") {
        true => format!("models/{name}"),
        false => format!("models/{name}.mdl"),
    }
}

/// What `Sources` are shared by. A model outside any tree has a key of
/// its own: the root of `models/x.mdl`, typed in the game folder, is "".
pub fn tree_key(batch: &Batch, arg: &str) -> String {
    match &batch.package {
        Some(p) => p.path().display().to_string(),
        None => tree_root(Path::new(arg)).map_or("no tree".into(), |r| format!("{}/", r.display())),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_model_outside_any_tree_does_not_share_the_tree_of_the_working_folder() {
        let batch = crate::source::Batch {
            package: None,
            stems: Vec::new(),
            root: String::new(),
        };
        let key = |arg| super::tree_key(&batch, arg);
        assert_eq!(key("models/a.mdl"), key("models/b/c.mdl"));
        assert_ne!(key("loose.mdl"), key("models/a.mdl"));
    }
}
