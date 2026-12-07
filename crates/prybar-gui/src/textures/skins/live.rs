//! Live update: the work PNGs are polled four times a second through
//! the service's change detector; a changed one is decoded off the UI
//! thread and lands in the grid, the 2D preview and the 3D view.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use gpui::{AppContext as _, Context};
use prybar_service::skin::{Manifest, SkinStatus, Watch};

use super::levels::{self, Landed};
use super::Work;
use crate::textures::view::TextureView;

/// How often the work files are checked; a save shows within two polls.
const POLL: Duration = Duration::from_millis(250);

impl TextureView {
    /// Starts watching `dir`; with `scan`, PNGs edited before (another
    /// session, another app) are loaded at once.
    pub(super) fn attach(
        &mut self,
        dir: PathBuf,
        man: Manifest,
        scan: bool,
        cx: &mut Context<Self>,
    ) {
        let files: Vec<String> = man.textures.iter().map(|t| t.file.clone()).collect();
        let watch = Watch::files(files.iter().map(|f| dir.join(f)).collect());
        self.skins.work = Some(Work { dir, man, watch });
        if scan {
            self.reload(files, true, cx);
        }
        if self.skins.poll.is_none() {
            self.skins.poll = Some(cx.spawn(async move |this, cx| loop {
                cx.background_executor().timer(POLL).await;
                if this.update(cx, |v, cx| v.poll_skins(cx)).is_err() {
                    break;
                }
            }));
        }
    }

    fn poll_skins(&mut self, cx: &mut Context<Self>) {
        let Some(w) = self.skins.work.as_mut() else {
            return;
        };
        let dir = w.dir.clone();
        let changed: Vec<String> = (w.watch.poll().into_iter())
            .filter_map(|p| {
                Some(
                    p.strip_prefix(&dir)
                        .ok()?
                        .to_string_lossy()
                        .replace('\\', "/"),
                )
            })
            .collect();
        if !changed.is_empty() {
            self.reload(changed, false, cx);
        }
    }

    /// Decodes `files` off the UI thread and shows them; unchanged files
    /// in a scan are left to the stock textures.
    pub(super) fn reload(&mut self, files: Vec<String>, scan: bool, cx: &mut Context<Self>) {
        let (Some(set), Some(w)) = (self.set.clone(), self.skins.work.as_ref()) else {
            return;
        };
        let dir = w.dir.clone();
        let jobs: Vec<levels::Job> = (files.into_iter())
            .map(|f| {
                let users = self.skins.users_of(&set, &f).into_iter();
                let cut = |i: usize| set.slots.get(i).is_some_and(|s| s.report.cutout);
                (f, users.map(|i| (i, cut(i))).collect())
            })
            .collect();
        let model = set.path.clone();
        let job = cx.background_spawn(async move { levels::decode(&dir, jobs, scan) });
        // Detached, not stored: a newer reload of another file must not
        // cancel this one. A model switched meanwhile drops the result.
        cx.spawn(async move |this, cx| {
            let (out, status) = job.await;
            let _ = this.update(cx, |v, cx| {
                if v.set.as_ref().is_some_and(|s| s.path == model) {
                    v.landed(out, status, cx)
                }
            });
        })
        .detach();
    }

    /// Swaps the new pictures in: thumbnails, badges, the 3D slot, and
    /// the 2D preview when it shows one of them. Only cheap work here:
    /// the time is kept so the frame budget can be checked.
    fn landed(&mut self, out: Landed, status: Option<SkinStatus>, cx: &mut Context<Self>) {
        let start = Instant::now();
        if let Some(s) = status {
            self.skins.changed = s.changed.into_iter().map(|f| (f.file.clone(), f)).collect();
        }
        let mut shown = false;
        for (i, levels, thumb) in out {
            shown |= i == self.selected;
            if let Some(dock) = &self.dock {
                let l = levels.clone();
                dock.update(cx, |vp, cx| vp.set_slot(i, l, cx));
            }
            let thumb = thumb.or_else(|| self.skins.thumbs.get(&i).cloned());
            if let Some(thumb) = thumb {
                let old = self.skins.live.insert(i, (levels, thumb));
                self.drops.extend(old.map(|o| o.1));
            }
        }
        if shown {
            self.refresh(cx);
        }
        self.skins.last_update_ms = start.elapsed().as_secs_f32() * 1000.0;
        cx.notify();
    }
}
