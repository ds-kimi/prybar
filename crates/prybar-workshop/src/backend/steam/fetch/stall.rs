use std::collections::VecDeque;
use std::time::{Duration, Instant};

use steamworks::PublishedFileId;

use super::batch::Batch;
use crate::backend::fetch::FetchEvent;
use crate::WorkshopError;

/// An item that moves no byte for this long is stuck (Steam offline,
/// item hidden); a fixed timeout of hours would help no one.
const STALL: Duration = Duration::from_secs(5 * 60);

impl Batch<'_> {
    pub(super) fn progress(&mut self, on_event: &mut dyn FnMut(FetchEvent)) {
        let mut stuck = Vec::new();
        for (&item_id, (last, moved)) in self.active.iter_mut() {
            if let Some((done, total)) = self
                .client
                .ugc()
                .item_download_info(PublishedFileId(item_id))
            {
                on_event(FetchEvent::Progress {
                    item_id,
                    done,
                    total,
                });
                if done != *last {
                    (*last, *moved) = (done, Instant::now());
                }
            }
            if moved.elapsed() > STALL {
                stuck.push(item_id);
            }
        }
        for item_id in stuck {
            self.active.remove(&item_id);
            let result = Err(WorkshopError::Steam(
                "download stalled for 5 minutes".into(),
            ));
            on_event(FetchEvent::Done { item_id, result });
        }
    }

    /// Steam keeps fetching what it was given; prybar only stops waiting.
    pub fn abandon(&mut self, queue: VecDeque<u64>, on_event: &mut dyn FnMut(FetchEvent)) {
        let ids: Vec<u64> = self.active.drain().map(|(id, _)| id).chain(queue).collect();
        for item_id in ids {
            let result = Err(WorkshopError::Cancelled);
            on_event(FetchEvent::Done { item_id, result });
        }
    }
}
