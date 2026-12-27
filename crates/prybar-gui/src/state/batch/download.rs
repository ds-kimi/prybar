use std::collections::HashSet;
use std::path::PathBuf;

use async_channel::Sender;
use gpui::Context;
use prybar_service::workshop::{DownloadProgress, DownloadReport, ItemOutcome, ItemStatus};

use super::{BatchRun, ItemState, Msg};
use crate::state::{AppState, ToastKind};

impl AppState {
    /// Downloads the ids or links typed on the Download screen for the
    /// Workshop game picked on the Publish screen. Items appear queued as
    /// soon as collections are resolved and tick off as each one lands.
    pub fn workshop_download(&mut self, ids: String, out: PathBuf, cx: &mut Context<Self>) {
        let Some(app_id) = self.tools.steam.target().map(|g| g.app_id) else {
            let why = "No Workshop game found. Install one through Steam, then reopen this screen.";
            return self.toast(ToastKind::Error, why.into(), cx);
        };
        let b = &mut self.batch;
        b.download = BatchRun::started(Some(out.clone()));
        let (cancel, keep, force) = (b.download.cancel.clone(), b.keep_gma, b.force_download);
        let download = self.tools.backend.download;
        let work = move |tx: Sender<Msg>| {
            let (mut seen, mut queued) = (HashSet::new(), Vec::new());
            let mut progress = |p: &DownloadProgress| forward(&tx, &mut seen, &mut queued, p);
            download(app_id, &[ids], &out, keep, force, &mut progress, &cancel)
        };
        self.stream_batch(work, |b| &mut b.download, downloaded, cx);
    }
}

/// Steam reports bytes many times a second; only state changes reach the
/// screen, and the queued items go as one list, so a big collection does
/// not redraw the screen once per item.
fn forward(
    tx: &Sender<Msg>,
    started: &mut HashSet<u64>,
    queued: &mut Vec<String>,
    p: &DownloadProgress,
) {
    let key = || key(p.item_id, &p.title);
    if p.stage == "queued" {
        return queued.push(key());
    }
    if !queued.is_empty() {
        drop(tx.try_send(Msg::Found(std::mem::take(queued))));
    }
    let msg = match p.stage {
        "downloading" | "extracting" if started.insert(p.item_id) => Msg::Started(key()),
        "done" => Msg::Settled(key(), ItemState::Done),
        "cancelled" => Msg::Settled(key(), ItemState::Cancelled),
        // The reason arrives with the report; the row turns red now.
        "failed" => Msg::Settled(key(), ItemState::Failed("Failed".into())),
        _ => return,
    };
    drop(tx.try_send(msg));
}

fn key(item_id: u64, title: &str) -> String {
    match title.is_empty() {
        true => item_id.to_string(),
        false => format!("{title} ({item_id})"),
    }
}

fn downloaded(
    s: &mut AppState,
    result: Result<DownloadReport, String>,
    cx: &mut Context<AppState>,
) {
    let report = match result {
        Ok(r) => r,
        Err(e) => {
            s.batch.download.fail(&e);
            return s.toast(ToastKind::Error, e, cx);
        }
    };
    for item in &report.items {
        let state = match (item.status, item) {
            (ItemStatus::Ok, _) => ItemState::Done,
            (ItemStatus::Cancelled, _) => ItemState::Cancelled,
            (_, ItemOutcome { error, .. }) => ItemState::Failed(error.clone().unwrap_or_default()),
        };
        let key = key(item.item_id, &item.title);
        s.batch.download.mark(&key, state);
    }
    let kind = match report.failed {
        0 => ToastKind::Info,
        _ => ToastKind::Error,
    };
    let (done, failed) = (report.downloaded, report.failed);
    let msg = format!("Downloaded {done} item(s), {failed} failed");
    s.toast(kind, msg, cx);
}
