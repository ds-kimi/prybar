//! The texture screen: the open model's materials, where each base
//! texture was found or looked for, and a zoomable preview of one of
//! them; or a lone VTF or image in the editor (`textures::editor`).

mod about;
mod canvas;
mod facts;
mod input;
mod load;
mod paint;
mod pan;
mod side;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;

use glam::Vec2;
use gpui::{Bounds, Context, Entity, FocusHandle, Pixels, Point, RenderImage, Subscription, Task};

use super::editor::Editor;
use super::pixels::Channels;
use super::skins::Skins;
use super::TextureSet;
use crate::viewport::view::Viewport;
pub use load::Work;
pub use pan::Pan;
pub use side::chip;

#[derive(Debug, Clone, Default, PartialEq)]
pub enum Status {
    #[default]
    Idle,
    Loading,
    Ready,
    Failed(String),
}

/// The decoded image on screen and the facts shown beside it.
pub struct Shown {
    pub image: Arc<RenderImage>,
    pub width: u32,
    pub height: u32,
}

#[derive(Default)]
pub struct TextureView {
    pub(crate) path: Option<PathBuf>,
    pub status: Status,
    pub set: Option<Arc<TextureSet>>,
    pub selected: usize,
    pub mip: u8,
    pub channels: Channels,
    /// Set when a lone texture is open instead of a model.
    pub editor: Option<Editor>,
    pub pan: Pan,
    pub shown: Option<Shown>,
    /// Why the selected texture cannot be shown, when it cannot.
    pub problem: Option<String>,
    pub(crate) drops: Vec<Arc<RenderImage>>,
    drag: Option<canvas::Drag>,
    tick: Option<std::time::Instant>,
    focus: Option<FocusHandle>,
    /// Window position of the preview region, for cursor math.
    area: Bounds<Pixels>,
    load: Option<Task<()>>,
    /// Only the newest decode matters.
    pub(crate) decode: Option<Task<()>>,
    /// Skin families, live edits and the build of a model's textures.
    pub skins: Skins,
    /// The app's 3D view, shown beside the preview with a model open.
    pub dock: Option<Entity<Viewport>>,
    pub(crate) dock_sub: Option<Subscription>,
}

impl TextureView {
    /// Switches to another model or lone texture; the same path again
    /// does nothing.
    pub fn show(&mut self, path: Option<PathBuf>, cx: &mut Context<Self>) {
        if path == self.path {
            return;
        }
        self.path = path.clone();
        (self.set, self.problem, self.decode) = (None, None, None);
        (self.selected, self.mip, self.pan) = (0, 0, Pan::default());
        self.drops.extend(self.shown.take().map(|s| s.image));
        let home = self.skins.home.take();
        self.drops.extend(self.skins.thumbs.drain().map(|t| t.1));
        self.drops.extend(self.skins.live.drain().map(|t| t.1 .1));
        self.skins = Skins {
            home,
            ..Skins::default()
        };
        self.status = match path {
            Some(_) => Status::Loading,
            None => Status::Idle,
        };
        let lone = path.as_deref().filter(|p| super::editor::is_texture(p));
        self.editor = lone.map(Editor::new);
        self.load = match lone {
            Some(p) => Some(super::editor::start(p.to_owned(), cx)),
            None => path.map(|p| load::start(p, cx)),
        };
        cx.notify();
    }

    /// Picks a material slot; mip and view start over for the new image.
    pub fn select(&mut self, slot: usize, cx: &mut Context<Self>) {
        (self.selected, self.mip, self.pan) = (slot, 0, Pan::default());
        self.refresh(cx);
    }

    /// Mip level, clamped to what the texture has.
    pub fn set_mip(&mut self, mip: u8, cx: &mut Context<Self>) {
        self.mip = mip.min(self.mip_count().saturating_sub(1));
        self.refresh(cx);
    }

    /// Zooms keeping the texel under the cursor in place.
    pub fn zoom(&mut self, at: Point<Pixels>, factor: f32) {
        let Some(shown) = &self.shown else { return };
        let b = self.area;
        let area = Vec2::new(f32::from(b.size.width), f32::from(b.size.height));
        let rel =
            Vec2::new(f32::from(at.x - b.origin.x), f32::from(at.y - b.origin.y)) - area / 2.0;
        let texels = Vec2::new(shown.width as f32, shown.height as f32);
        self.pan.zoom_at(rel, factor, area, texels);
    }
}
