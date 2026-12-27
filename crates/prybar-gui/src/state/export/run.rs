use std::path::PathBuf;

use gpui::Context;
use prybar_service::deps::{self, BundleRequest, DepsOptions};
use prybar_service::model::{self, RenderOptions};

use super::{done, Shot, BUNDLE, DEPS, RENDER};
use crate::state::batch::{BatchRun, Msg};
use crate::state::AppState;

impl AppState {
    /// Exports the picked folder or the selected model to glTF, listing
    /// the models first so the screen shows them queued.
    pub fn export_selected(&mut self, out: PathBuf, cx: &mut Context<Self>) {
        let Some(arg) = self.input_arg() else { return };
        self.batch.export = BatchRun::started(Some(out.clone()));
        let opts = done::options(&self.export, &self.batch, out);
        let work = move |tx: async_channel::Sender<Msg>| {
            if let Ok(found) = prybar_service::source::expand(&arg, opts.recursive) {
                let keys = found.stems.iter().map(|s| format!("{s}.mdl")).collect();
                drop(tx.try_send(Msg::Found(keys)));
            }
            let started = |m: &str| drop(tx.try_send(Msg::Started(m.to_owned())));
            model::export(&[arg], &opts, &started).map_err(|e| e.to_string())
        };
        self.stream_batch(work, |b| &mut b.export, done::exported, cx);
    }

    /// Renders the selected model into `out` and keeps the picture.
    pub fn render_selected(&mut self, out: PathBuf, cx: &mut Context<Self>) {
        let Some(arg) = self.model_arg() else { return };
        let opts = RenderOptions {
            grid: if self.export.sheet { 4 } else { 1 },
            background: Some([36, 38, 43, 255]),
            ..Default::default()
        };
        let of = Some(arg.clone());
        let work = move || done::shot(&arg, &opts, &out);
        let apply = move |s: &mut AppState, r: Shot| {
            let msg = format!("Rendered {}", r.file.display());
            s.export.shot = Some(r).filter(|_| s.model_arg() == of);
            msg
        };
        self.run_job(RENDER.into(), work, apply, cx);
    }

    /// Lists every file the input needs and where each was found.
    pub fn find_deps(&mut self, cx: &mut Context<Self>) {
        let Some(arg) = self.input_arg().filter(|_| !self.is_running(DEPS)) else {
            return;
        };
        let of = Some(arg.clone());
        let opts = DepsOptions {
            with: None,
            recursive: !self.batch.shallow,
            game_dirs: None,
        };
        let work = move || deps::deps(&[arg], &opts).map_err(|e| e.to_string());
        let apply = move |s: &mut AppState, r: deps::DepsReport| {
            // A list of what another file needs says nothing here.
            if s.input_arg() != of {
                return String::new();
            }
            let msg = format!("{} files, {} missing", r.files.len(), r.missing.len());
            s.export.deps = Some(r);
            msg
        };
        self.run_job(DEPS.into(), work, apply, cx);
    }

    /// Copies the dependencies into a folder, or packs a `.gma`/`.vpk`
    /// when `out` ends so.
    pub fn bundle_selected(&mut self, out: PathBuf, cx: &mut Context<Self>) {
        let Some(arg) = self.input_arg() else { return };
        let of = Some(arg.clone());
        let req = BundleRequest {
            models: vec![arg],
            out,
            deps: DepsOptions {
                with: None,
                recursive: !self.batch.shallow,
                game_dirs: None,
            },
            skip_game: self.export.skip_game,
            overwrite: self.export.overwrite,
        };
        let work = move || deps::bundle(&req).map_err(|e| e.to_string());
        let apply = move |s: &mut AppState, r: deps::BundleReport| {
            let msg = format!(
                "Bundled {} files, {} missing",
                r.files.len(),
                r.missing.len()
            );
            s.export.bundled = Some(r).filter(|_| s.input_arg() == of);
            msg
        };
        self.run_job(BUNDLE.into(), work, apply, cx);
    }
}
