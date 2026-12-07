//! Encoding with the panel's settings, off the UI thread. A new change
//! replaces the running encode, and Cancel drops it: its answer never
//! lands, so a slow 4096 texture cannot overwrite newer settings.

use std::sync::Arc;

use gpui::{AppContext as _, Context};
use prybar_service::texture::encode_image;
use prybar_vtf::{EncodeOptions, Vtf};

use super::{Encoding, Options, Output, Side, Source};
use crate::textures::view::TextureView;

impl TextureView {
    /// Starts encoding the source with the current settings.
    pub fn encode(&mut self, cx: &mut Context<Self>) {
        let Some(ed) = self.editor.as_mut() else {
            return;
        };
        let Some(src) = ed.source.clone() else {
            return;
        };
        let options = ed.options.clone();
        let job = cx.background_spawn(async move { run(&src, &options) });
        ed.encoding = Encoding::Busy;
        ed.job = Some(cx.spawn(async move |this, cx| {
            let out = job.await;
            let _ = this.update(cx, |v, cx| v.encoded(out, cx));
        }));
        cx.notify();
    }

    pub(super) fn encoded(&mut self, out: Result<Output, String>, cx: &mut Context<Self>) {
        let Some(ed) = self.editor.as_mut() else {
            return;
        };
        ed.job = None;
        ed.encoding = match out {
            Ok(o) => Encoding::Done(Arc::new(o)),
            Err(e) => Encoding::Failed(e),
        };
        // The compressed side shows the new result; the source is unchanged.
        if ed.side == Side::Compressed {
            self.mip = self.mip.min(self.mip_count().saturating_sub(1));
            self.refresh(cx);
        }
        cx.notify();
    }

    /// Stops waiting for the running encode; the settings stay as set.
    pub fn cancel_encode(&mut self, cx: &mut Context<Self>) {
        if let Some(ed) = self.editor.as_mut().filter(|e| e.busy()) {
            ed.job = None;
            ed.encoding = Encoding::Cancelled;
        }
        cx.notify();
    }
}

/// Animated, cubemap and volume files keep their payload: re-encoding the
/// first frame or face would silently drop the rest.
fn run(src: &Source, o: &Options) -> Result<Output, String> {
    if let Some(v) = &src.vtf {
        EncodeOptions::like(&v.header).map_err(|e| format!("{e}: use Save flags"))?;
    }
    let e = encode_image(src.image.clone(), None, &o.settings()).map_err(|e| e.to_string())?;
    let vtf = Vtf::parse(e.bytes.clone()).map_err(|e| e.to_string())?;
    Ok(Output {
        format: vtf.format_name(),
        bytes: Arc::new(e.bytes),
        vtf,
        resized_from: e.resized_from,
        notes: e.notes,
    })
}
