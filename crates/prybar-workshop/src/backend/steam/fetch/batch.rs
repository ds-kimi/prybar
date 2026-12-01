use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::Receiver;
use std::time::Instant;

use steamworks::{Client, PublishedFileId, SteamError};

use super::download::installed;
use crate::backend::fetch::FetchEvent;
use crate::WorkshopError;

/// Items handed to Steam at once. Enough that Steam always has the next
/// one queued; more would only reorder its queue, not add bandwidth.
const IN_FLIGHT: usize = 16;

/// Items handed to Steam: bytes last seen (`u64::MAX` until Steam starts
/// on it) and when they last moved, plus when anything last moved.
pub struct Batch<'a> {
    pub(super) client: &'a Client,
    pub(super) active: HashMap<u64, (u64, Instant)>,
    pub(super) any: Instant,
}

impl<'a> Batch<'a> {
    pub fn new(client: &'a Client) -> Self {
        let (active, any) = (HashMap::new(), Instant::now());
        Batch {
            client,
            active,
            any,
        }
    }

    pub fn busy(&self) -> bool {
        !self.active.is_empty()
    }

    pub fn fill(&mut self, queue: &mut VecDeque<u64>, on_event: &mut dyn FnMut(FetchEvent)) {
        while self.active.len() < IN_FLIGHT {
            let Some(item_id) = queue.pop_front() else {
                return;
            };
            if self
                .client
                .ugc()
                .download_item(PublishedFileId(item_id), true)
            {
                self.active.insert(item_id, (u64::MAX, Instant::now()));
                continue;
            }
            let why = "Steam refused the download (not a Workshop item of this game)";
            let result = Err(WorkshopError::Steam(why.into()));
            on_event(FetchEvent::Done { item_id, result });
        }
    }

    /// Finished items, then progress and stall checks for the rest.
    /// Results for ids not in this batch (Steam's own updates) are ignored.
    pub fn poll(
        &mut self,
        rx: &Receiver<(u64, Option<SteamError>)>,
        on_event: &mut dyn FnMut(FetchEvent),
    ) {
        while let Ok((item_id, error)) = rx.try_recv() {
            if self.active.remove(&item_id).is_none() {
                continue;
            }
            self.any = Instant::now();
            let result = match error {
                Some(e) => Err(WorkshopError::Steam(e.to_string())),
                None => installed(self.client, item_id).ok_or_else(|| {
                    WorkshopError::Steam("finished but Steam reports no install".into())
                }),
            };
            on_event(FetchEvent::Done { item_id, result });
        }
        self.progress(on_event);
    }
}
