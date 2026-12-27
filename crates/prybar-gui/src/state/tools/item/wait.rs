use std::time::Duration;

use gpui::Context;

use super::History;
use crate::state::AppState;

impl AppState {
    /// Ends a busy wait: a selected item asks again, any other one is
    /// ready to when it is next selected. Try again started a newer
    /// attempt, which this timer leaves alone.
    pub(super) fn ask_after(
        &mut self,
        id: u64,
        attempt: u32,
        wait: Duration,
        cx: &mut Context<Self>,
    ) {
        let timer = cx.background_executor().timer(wait);
        cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |s, cx| {
                let h = &mut s.tools.item.history;
                if matches!(h.get(&id), Some(History::Busy { attempt: a, .. }) if *a == attempt) {
                    h.insert(id, History::Waiting(attempt));
                    s.fetch_history(id, cx);
                }
            });
        })
        .detach();
    }
}
