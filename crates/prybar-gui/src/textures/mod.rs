//! A model's materials and base textures, looked up once per model and
//! shared by the 3D view and the texture screen.

mod chain;
pub mod editor;
pub mod pixels;
pub mod skins;
pub mod view;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use prybar_mdl::ir::ModelIr;
use prybar_service::skin::{self, SkinReport};
use prybar_service::texture::{self, MaterialReport, Sources};
use prybar_vtf::Image;

/// What the file says about one base texture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub width: u32,
    pub height: u32,
    pub format: &'static str,
    pub mips: u8,
    pub location: String,
}

/// One material slot of the model, in model order.
pub struct Slot {
    pub report: MaterialReport,
    pub info: Option<Info>,
    /// Why the texture could not be shown, when it could not.
    pub error: Option<String>,
}

impl Slot {
    /// One line for the list: the base texture, or that it is missing.
    pub fn summary(&self) -> String {
        match (&self.report.base_texture, &self.info) {
            (Some(b), Some(_)) => b.clone(),
            (_, None) => "Missing".into(),
            (None, Some(_)) => String::new(),
        }
    }
}

/// A model to show, as the 3D view and the texture lookup know it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Subject {
    pub path: PathBuf,
    /// Searched for materials before anything else: the project of a
    /// model just imported, whose materials are not in the game yet.
    pub with: Option<PathBuf>,
    /// Which import made it: the same path again is another model.
    pub run: u64,
}

impl From<PathBuf> for Subject {
    fn from(path: PathBuf) -> Self {
        Subject {
            path,
            ..Subject::default()
        }
    }
}

pub struct TextureSet {
    pub path: PathBuf,
    pub slots: Vec<Slot>,
    /// Mips per slot for the GPU, largest first, at most
    /// `chain::GPU_SIDE` wide; empty where the texture is missing.
    pub gpu: Arc<Vec<Vec<Image>>>,
    pub sources: Sources,
    /// The parsed model, for UV templates.
    pub ir: Arc<ModelIr>,
    /// Skin families and what each material's alpha is for.
    pub skins: SkinReport,
}

type Key = (Subject, chain::Stamp);

/// The last model's set: the 3D view and the texture screen ask for the
/// same one, and opening every game VPK twice would double the wait.
static LAST: Mutex<Option<(Key, Arc<TextureSet>)>> = Mutex::new(None);

/// Blocking: call it off the UI thread. The lock is held while loading
/// so a second caller waits for the first and reuses its result.
pub fn load(model: &Subject, ir: Arc<ModelIr>) -> Arc<TextureSet> {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let games = game_dirs();
    let path = &model.path;
    let key = (model.clone(), chain::stamp(path, &games));
    if let Some(last) = last.as_ref().filter(|l| l.0 == key) {
        return last.1.clone();
    }
    let sources = Sources::for_model(&path.to_string_lossy(), &games);
    let sources = sources.with_override(model.with.as_deref());
    let (slots, gpu) = texture::materials(&ir, &sources)
        .into_iter()
        .map(|report| chain::slot(report, &sources))
        .unzip();
    let skins = skin::report_for(&ir, &sources, &path.to_string_lossy());
    let (path, gpu) = (path.to_owned(), Arc::new(gpu));
    #[rustfmt::skip]
    let set = Arc::new(TextureSet { path, slots, gpu, sources, ir, skins });
    *last = Some((key, set.clone()));
    set
}

/// Game folders from the config; none when it cannot be read, so a
/// broken config only means fewer textures found.
fn game_dirs() -> Vec<PathBuf> {
    prybar_tools::config::load_default()
        .map(|c| c.games.into_iter().map(|g| g.game_dir).collect())
        .unwrap_or_default()
}
