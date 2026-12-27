use std::sync::Arc;

use gpui::{point, px, size, Bounds, Context, Pixels, RenderImage, Task};

use super::Viewport;
use crate::viewport::render::{Cmd, Frame, Worker};

/// Frames are drawn at device size, so they map 1:1 to pixels. A frame
/// from before a resize keeps its own size, centered, until the new one
/// lands: no stretch and no blur, only a moment of margin.
pub fn native(b: Bounds<Pixels>, img: &RenderImage, scale: f32) -> Bounds<Pixels> {
    let d = img.size(0);
    let (w, h) = (px(d.width.0 as f32 / scale), px(d.height.0 as f32 / scale));
    let origin = point(
        b.origin.x + (b.size.width - w) / 2.0,
        b.origin.y + (b.size.height - h) / 2.0,
    );
    Bounds::new(origin, size(w, h))
}

/// BGRA bytes into a GPUI image; `None` when the sizes disagree.
pub fn image(f: Frame) -> Option<Arc<RenderImage>> {
    let buf = image::RgbaImage::from_raw(f.width, f.height, f.bgra)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// Starts the render thread when none runs, with the textures the last
/// one had; live edits are sent again by the texture screen.
pub fn worker(v: &mut Viewport, cx: &mut Context<Viewport>) {
    if v.worker.is_some() {
        return;
    }
    let worker = Worker::spawn();
    // The pump lives as long as the worker: first in `tasks`.
    v.tasks.insert(0, pump(worker.rx.clone(), cx));
    if let Some(set) = &v.textures {
        worker.send(Cmd::Materials(set.gpu.clone()));
    }
    v.live.clear();
    v.worker = Some(worker);
}

/// Moves render thread answers onto the UI thread as they arrive. When
/// the thread ends (no GPU, or a lost one) the next model starts another.
pub fn pump(
    rx: async_channel::Receiver<crate::viewport::render::Output>,
    cx: &mut Context<Viewport>,
) -> Task<()> {
    cx.spawn(async move |this, cx| {
        while let Ok(msg) = rx.recv().await {
            if this.update(cx, |v, cx| v.accept(msg, cx)).is_err() {
                return;
            }
        }
        let _ = this.update(cx, |v, _| v.worker = None);
    })
}
