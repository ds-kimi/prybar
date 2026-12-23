use std::path::PathBuf;

use gpui::Context;
use prybar_service::import::{self, ImportOptions, ImportReport, Up};
use prybar_service::model::GltfUnits;
use prybar_service::tools::Game;

use super::{done, Request};
use crate::state::batch::{precheck, BatchRun, Msg};
use crate::state::{AppState, Screen, ToastKind};

const ONE_INPUT: &str =
    "Import takes one file or a folder, so only the first was taken. Put the files in one folder to import them all.";

/// The real import behind the backend pointer. What studiomdl lacks is
/// said before anything is written.
pub fn import(
    game: Option<&Game>,
    args: &[String],
    opts: &ImportOptions,
    progress: &(dyn Fn(&str) + Sync),
) -> Result<ImportReport, String> {
    if let Some(game) = game.filter(|_| opts.compile) {
        precheck(game)?;
    }
    import::import(args, opts, progress).map_err(|e| e.to_string())
}

impl AppState {
    /// Brings `path` to the Import screen's input field.
    pub fn give_import(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        if self.import.given.is_some() {
            // Several at once: the field holds one, so the first stays.
            return self.toast(ToastKind::Error, ONE_INPUT.into(), cx);
        }
        if path.is_file() {
            self.remember(path.clone());
        }
        self.import.given = Some(path);
        self.navigate(Screen::Import, cx);
        cx.notify();
    }

    /// Imports what `req` names with the screen's options, listing the
    /// files first so the screen shows them queued.
    pub fn run_import(&mut self, req: Request, cx: &mut Context<Self>) {
        let game = self.tools.games.get(self.tools.game).cloned();
        self.batch.import = BatchRun::started(Some(req.out.clone()));
        let args = [req.input.clone()];
        let opts = self.import_options(req, game.as_ref());
        (self.import.report, self.import.error) = (None, None);
        let import = self.tools.backend.import;
        let work = move |tx: async_channel::Sender<Msg>| {
            if let Ok((files, _)) = import::inputs(&args[0], opts.recursive) {
                let keys = files.iter().map(|f| f.display().to_string()).collect();
                drop(tx.try_send(Msg::Found(keys)));
            }
            // The compiles that follow are named by their QC, which is
            // no item of its own.
            let started = |m: &str| {
                if import::readable(m) {
                    drop(tx.try_send(Msg::Started(m.to_owned())));
                }
            };
            import(game.as_ref(), &args, &opts, &started)
        };
        self.stream_batch(work, |b| &mut b.import, done::imported, cx);
    }

    /// The service options the switches and fields stand for.
    fn import_options(&self, req: Request, game: Option<&Game>) -> ImportOptions {
        let x = &self.import;
        ImportOptions {
            out: req.out,
            recursive: !x.shallow,
            flat: x.flat,
            game: game.map(|g| g.name.clone()),
            compile: x.compile,
            like: req.like,
            name: req.name,
            units: x.source_units.then_some(GltfUnits::Source),
            up: if x.z_up { Up::Z } else { Up::Y },
            scale: req.scale,
            fps: req.fps,
            overwrite: x.overwrite,
            no_materials: x.no_materials,
            cancel: Some(self.batch.import.cancel.clone()),
        }
    }
}
