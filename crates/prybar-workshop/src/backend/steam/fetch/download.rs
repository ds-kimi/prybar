use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

use steamworks::{Client, DownloadItemResult, ItemState, PublishedFileId};

use super::super::wait::init;
use super::batch::Batch;
use crate::backend::fetch::{FetchEvent, WorkshopNode};
use crate::WorkshopError;

const TICK: Duration = Duration::from_millis(50);

/// Steam fetches the bytes itself, in parallel chunks from its content
/// servers, so prybar cannot split one file further; what it can do is
/// keep Steam's queue full so no time is lost between items. The client
/// is dropped on return, so Steam stops showing the game as running.
pub fn download(
    app_id: u32,
    nodes: &[WorkshopNode],
    force: bool,
    on_event: &mut dyn FnMut(FetchEvent),
    cancel: &AtomicBool,
) -> Result<(), WorkshopError> {
    let client = init(app_id)?;
    let (tx, rx) = channel();
    let _handle = client.register_callback(move |r: DownloadItemResult| {
        let _ = tx.send((r.published_file_id.0, r.error));
    });
    let mut queue = split(&client, nodes, force, on_event);
    let mut batch = Batch::new(&client);
    while !queue.is_empty() || batch.busy() {
        if cancel.load(Ordering::Relaxed) {
            batch.abandon(queue, on_event);
            return Ok(());
        }
        batch.fill(&mut queue, on_event);
        client.run_callbacks();
        batch.poll(&rx, on_event);
        std::thread::sleep(TICK);
    }
    Ok(())
}

/// Current installs are reported at once; the rest is queued for Steam.
fn split(
    client: &Client,
    nodes: &[WorkshopNode],
    force: bool,
    on_event: &mut dyn FnMut(FetchEvent),
) -> VecDeque<u64> {
    let mut queue = VecDeque::new();
    for node in nodes {
        match fresh(client, node, force) {
            Some(path) => on_event(FetchEvent::Done {
                item_id: node.item_id,
                result: Ok(path),
            }),
            None => queue.push_back(node.item_id),
        }
    }
    queue
}

/// Only an install Steam calls current and that is not older than the
/// item's last update counts; a folder that merely exists may be stale.
fn fresh(client: &Client, node: &WorkshopNode, force: bool) -> Option<PathBuf> {
    let id = PublishedFileId(node.item_id);
    let state = client.ugc().item_state(id);
    let current = state.contains(ItemState::INSTALLED) && !state.contains(ItemState::NEEDS_UPDATE);
    let path = installed(client, node.item_id)?;
    let info = client.ugc().item_install_info(id)?;
    (!force && current && info.timestamp >= node.time_updated).then_some(path)
}

pub fn installed(client: &Client, item_id: u64) -> Option<PathBuf> {
    let info = client.ugc().item_install_info(PublishedFileId(item_id))?;
    Some(PathBuf::from(info.folder))
}
