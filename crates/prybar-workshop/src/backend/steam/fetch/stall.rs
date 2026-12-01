use std::collections::VecDeque;
use std::time::{Duration, Instant};

use steamworks::PublishedFileId;

use super::batch::Batch;
use crate::backend::fetch::FetchEvent;
use crate::WorkshopError;

/// A started item that moves no byte for this long is stuck, and so is
/// the whole batch when nothing moved at all (Steam offline). Items still
/// waiting in Steam's queue are not timed: a slow first item must not
/// fail the fifteen behind it.
const STALL: Duration = Duration::from_secs(5 * 60);

impl Batch<'_> {
    pub(super) fn progress(&mut self, on_event: &mut dyn FnMut(FetchEvent)) {
        let (mut stuck, mut any_moved) = (Vec::new(), false);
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
                if total > 0 && done != *last {
                    (*last, *moved, any_moved) = (done, Instant::now(), true);
                }
            }
            if *last != u64::MAX && moved.elapsed() > STALL {
                stuck.push(item_id);
            }
        }
        if any_moved {
            self.any = Instant::now();
        } else if self.any.elapsed() > STALL {
            stuck = self.active.keys().copied().collect();
        }
        let why = || WorkshopError::Steam("download stalled for 5 minutes".into());
        self.fail(stuck, &why, on_event);
    }

    fn fail(
        &mut self,
        ids: Vec<u64>,
        why: &dyn Fn() -> WorkshopError,
        on_event: &mut dyn FnMut(FetchEvent),
    ) {
        for item_id in ids {
            self.active.remove(&item_id);
            on_event(FetchEvent::Done {
                item_id,
                result: Err(why()),
            });
        }
    }

    /// Steam keeps fetching what it was given; prybar only stops waiting.
    pub fn abandon(&mut self, queue: VecDeque<u64>, on_event: &mut dyn FnMut(FetchEvent)) {
        let ids: Vec<u64> = self.active.keys().copied().chain(queue).collect();
        self.fail(ids, &|| WorkshopError::Cancelled, on_event);
    }
}
