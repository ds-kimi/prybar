use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;

use super::extract::{extract_loop, Progress, Sink};
use super::outcome::{not_found, outcome, tick};
use super::resolve::resolve;
use super::{CollectionInfo, DownloadOptions, DownloadReport, ItemOutcome, ItemStatus};
use crate::backend::fetch::{Fetch, FetchEvent};
use crate::WorkshopError;

/// Extraction is CPU and disk work; a few threads keep up with any
/// connection without starving the machine.
const EXTRACTORS: usize = 4;

pub fn run(
    fetch: &dyn Fetch,
    opts: &DownloadOptions,
    progress: Progress,
    cancel: &AtomicBool,
) -> Result<DownloadReport, WorkshopError> {
    if opts.ids.is_empty() {
        let why = "give at least one item or collection id";
        return Err(WorkshopError::invalid("ids", why));
    }
    std::fs::create_dir_all(&opts.out).map_err(|e| WorkshopError::io(&opts.out, e))?;
    progress(&tick(0, 0, &Default::default(), "resolving"));
    let resolved = resolve(fetch, opts.app_id, &opts.ids)?;
    let sink = Sink {
        items: &resolved.items,
        slots: Mutex::new(vec![None; resolved.items.len()]),
        progress: Mutex::new(progress),
    };
    pipeline(fetch, opts, &sink, cancel)?;
    let mut items: Vec<_> = resolved.missing.iter().map(|&id| not_found(id)).collect();
    items.extend(sink.collect());
    Ok(tally(opts, resolved.collections, items, cancel))
}

fn tally(
    opts: &DownloadOptions,
    collections: Vec<CollectionInfo>,
    items: Vec<ItemOutcome>,
    cancel: &AtomicBool,
) -> DownloadReport {
    let counted = |s| items.iter().filter(|i| i.status == s).count();
    DownloadReport {
        out: opts.out.clone(),
        downloaded: counted(ItemStatus::Ok),
        failed: items.len() - counted(ItemStatus::Ok) - counted(ItemStatus::Cancelled),
        cancelled: cancel.load(Ordering::Relaxed),
        collections,
        items,
    }
}

/// Steam downloads while finished items are extracted on worker threads,
/// so a big collection costs about its download time, not the sum.
fn pipeline(
    fetch: &dyn Fetch,
    opts: &DownloadOptions,
    sink: &Sink,
    cancel: &AtomicBool,
) -> Result<(), WorkshopError> {
    let items = sink.items;
    let index: HashMap<u64, usize> = (0..items.len()).map(|i| (items[i].item_id, i)).collect();
    (0..items.len()).for_each(|i| sink.emit(i, "queued", 0, 0));
    let (tx, rx) = channel::<(usize, PathBuf)>();
    let rx = Mutex::new(rx);
    std::thread::scope(|scope| {
        // Moved in so it drops when this closure ends, letting workers stop.
        let tx = tx;
        for _ in 0..EXTRACTORS.min(items.len()) {
            scope.spawn(|| extract_loop(&rx, opts, sink, cancel));
        }
        let mut on_event = |event| handle(sink, &index, &tx, event);
        fetch.download(opts.app_id, items, opts.force, &mut on_event, cancel)
    })
}

fn handle(
    sink: &Sink,
    index: &HashMap<u64, usize>,
    tx: &Sender<(usize, PathBuf)>,
    event: FetchEvent,
) {
    let (FetchEvent::Done { item_id, .. } | FetchEvent::Progress { item_id, .. }) = &event;
    // Steam may report items it was not asked for; they are not ours.
    let Some(&i) = index.get(item_id) else {
        return;
    };
    match event {
        FetchEvent::Progress { done, total, .. } => sink.emit(i, "downloading", done, total),
        FetchEvent::Done {
            result: Ok(path), ..
        } => {
            sink.emit(i, "extracting", 0, 0);
            drop(tx.send((i, path)));
        }
        FetchEvent::Done { result: Err(e), .. } => {
            let why = Some(e.to_string());
            sink.finish(i, outcome(&sink.items[i], ItemStatus::of(&e), why));
        }
    }
}
