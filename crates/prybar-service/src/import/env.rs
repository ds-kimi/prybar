use super::{Folder, ImportOptions};
use crate::model::{include_path, open, shared};
use crate::texture::Sources;
use crate::{tools, Result, ServiceError};
use prybar_import::Qc;
use prybar_mdl::ModelIr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// What the models of one call share.
pub struct Env {
    /// Where the game finds materials.
    pub sources: Sources,
    pub like: Option<Arc<ModelIr>>,
    /// `like` with the sequences of its `$includemodel` files.
    pub shared: Option<Arc<ModelIr>>,
    /// Which of those files could not be used, and why.
    pub unshared: Vec<String>,
    /// `like`, when it is a QC.
    pub qc: Option<PathBuf>,
    /// `$modelname` as it goes into the QC.
    pub name: Option<String>,
}

impl Env {
    /// Checks what `opts` asks for before any of the `count` files is
    /// read.
    pub fn new(opts: &ImportOptions, count: usize) -> Result<Self> {
        let qc = opts.like.as_ref().map(PathBuf::from);
        let qc = qc.filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("qc")));
        check(opts, count, qc.is_some())?;
        let games = match opts.game.as_deref() {
            Some(name) if opts.compile => vec![tools::studiomdl(name)?.0],
            Some(name) => vec![tools::game(name)?],
            None => tools::config_get().map(|c| c.games).unwrap_or_default(),
        };
        let dirs: Vec<PathBuf> = games.into_iter().map(|g| g.game_dir).collect();
        let mut sources = Sources::games(&dirs);
        let model = opts.like.as_deref().filter(|_| qc.is_none());
        if let Some(model) = model {
            sources = Sources::with_model(model, &sources);
        }
        let like = model.map(open).transpose()?.map(Arc::new);
        let shared = like.as_ref().map(|l| shared(l, &sources));
        let (shared, unshared) = shared.unwrap_or_default();
        Ok(Env {
            sources,
            like,
            shared,
            unshared,
            qc,
            name: opts.name.as_deref().map(modelname).transpose()?,
        })
    }

    /// The QC to keep, with what it includes, and the folder it is in.
    pub fn read_qc(&self) -> Result<Option<(Qc, Folder)>> {
        let Some(path) = &self.qc else {
            return Ok(None);
        };
        let shown = path.display();
        if !path.is_file() {
            return Err(ServiceError::NotFound(shown.to_string()));
        }
        let name = path.file_name().and_then(|n| n.to_str());
        let name = name.ok_or_else(|| ServiceError::invalid(shown, "unreadable file name"))?;
        let mut folder = Folder(path.parent().unwrap_or(Path::new("")).to_path_buf());
        let qc = Qc::read(name, &mut folder);
        let qc = qc.map_err(|e| ServiceError::invalid(path.display(), e))?;
        Ok(Some((qc, folder)))
    }
}

fn check(opts: &ImportOptions, count: usize, qc: bool) -> Result<()> {
    let bad = |n: f64| !(n.is_finite() && n > 0.0);
    let wrong = [
        (
            opts.compile && opts.game.is_none(),
            "compile needs a game: name one of the configured games",
        ),
        (
            count > 1 && opts.name.is_some(),
            "name is for one model, and the input names several",
        ),
        (
            count > 1 && qc,
            "a QC to keep (like) is for one model, and the input names several",
        ),
        (
            qc && opts.name.is_some(),
            "the QC to keep (like) has its own $modelname: leave out name, or edit the QC",
        ),
        (
            opts.fps.is_some_and(|f| bad(f.into())) || opts.scale.is_some_and(bad),
            "fps and scale must be numbers above 0",
        ),
    ];
    match wrong.iter().find(|w| w.0) {
        Some((_, why)) => Err(ServiceError::Usage((*why).into())),
        None => Ok(()),
    }
}

/// `raw` the way the engine writes it, without the `models/` that
/// studiomdl adds.
fn modelname(raw: &str) -> Result<String> {
    let path = include_path(raw);
    let name = path.strip_prefix("models/").unwrap_or(&path);
    let file = name.rsplit('/').next().unwrap_or(name);
    if file == ".mdl" || name.contains(|c: char| c.is_control() || "\"*?<>|".contains(c)) {
        let why = format!("{raw:?} is no model name: use a path like props/crate.mdl");
        return Err(ServiceError::Usage(why));
    }
    Ok(name.to_owned())
}
