//! The log's lines. Only those in sight are laid out: a big model prints
//! thousands, and the window draws again for each new one.

use gpui::{div, list, prelude::*, px, App, Entity, ListAlignment, ListState, Window};

use crate::app::Root;
use crate::theme::prybar::Tokens;

#[derive(IntoElement)]
pub struct Rows {
    pub root: Entity<Root>,
    pub count: usize,
    /// Tells this log from another, or from itself with lines dropped.
    pub first: usize,
    pub running: bool,
    pub t: Tokens,
}

struct Seen {
    list: ListState,
    first: usize,
    running: bool,
}

impl RenderOnce for Rows {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let seen = window.use_keyed_state("pb-log-rows", cx, |_, _| Seen {
            list: ListState::new(0, ListAlignment::Top, px(200.)),
            first: 0,
            running: false,
        });
        let state = seen.update(cx, |s, _| s.follow(&self));
        let (root, t) = (self.root, self.t);
        list(state, move |ix, _, cx| {
            let run = &root.read(cx).state.read(cx).tools.compile;
            let line = run.lines.get(ix).map(|l| {
                div()
                    .debug_selector(|| format!("pb-log-line-{ix}"))
                    .text_color([t.text, t.rust, t.danger][l.kind as usize])
                    .child(l.text.clone())
            });
            line.unwrap_or_else(div).into_any_element()
        })
        .size_full()
    }
}

impl Seen {
    /// Takes in the lines added since, and keeps to the end while they
    /// still arrive. A log drawn anew starts there too.
    fn follow(&mut self, now: &Rows) -> ListState {
        let old = self.list.item_count();
        let new = self.first != now.first || now.count < old;
        if new {
            self.list.reset(now.count);
        } else if now.count > old {
            self.list.splice(old..old, now.count - old);
        }
        if new || now.running || self.running {
            self.list.scroll_to_end();
        }
        (self.first, self.running) = (now.first, now.running);
        self.list.clone()
    }
}
