//! The docked 3D view and the grid show the same skin: a family tab
//! repicks the 3D view, the 3D view's skin chip moves the tabs, and
//! live edits are sent again whenever the 3D view reloads its textures.

use gpui::{Context, Entity};

use crate::textures::view::TextureView;
use crate::viewport::mesh::Pick;
use crate::viewport::view::Viewport;

impl TextureView {
    /// The Textures screen with the app's 3D view docked beside it.
    pub fn docked(dock: Entity<Viewport>, cx: &mut Context<Self>) -> Self {
        let sub = cx.observe(&dock, |v, dock, cx| v.dock_changed(&dock, cx));
        let mut v = TextureView::default();
        (v.dock, v.dock_sub) = (Some(dock), Some(sub));
        v
    }

    /// Shows family `f` in the grid and the 3D view. The selection keeps
    /// its place in the grid, so the same part of the model stays picked.
    pub fn set_family(&mut self, f: usize, cx: &mut Context<Self>) {
        let Some(set) = self.set.clone() else { return };
        if f >= set.skins.families.len() {
            return;
        }
        let at = (set.skins.family_materials(self.skins.family).iter())
            .position(|&m| m == self.selected);
        self.skins.family = f;
        let now = set.skins.family_materials(f);
        if let Some(&m) = at.and_then(|i| now.get(i)).or(now.first()) {
            self.select(m, cx);
        }
        if let Some(dock) = &self.dock {
            dock.update(cx, |vp, cx| {
                let pick = Pick {
                    skin: f,
                    ..vp.pick.clone()
                };
                vp.repick(pick, cx)
            });
        }
        cx.notify();
    }

    fn dock_changed(&mut self, dock: &Entity<Viewport>, cx: &mut Context<Self>) {
        let (skin, ready, live) = {
            let vp = dock.read(cx);
            (
                vp.pick.skin,
                vp.textures.is_some() && vp.path_is(self.path.as_deref()),
                vp.live.clone(),
            )
        };
        if ready && skin != self.skins.family {
            self.set_family(skin, cx);
        }
        let resend: Vec<_> = (self.skins.live.iter())
            .filter(|(i, _)| ready && !live.contains(i))
            .map(|(&i, (l, _))| (i, l.clone()))
            .collect();
        for (i, l) in resend {
            dock.update(cx, |vp, cx| vp.set_slot(i, l, cx));
        }
    }
}

/// The docked 3D view, sized to share a row with the 2D preview.
pub fn dock(v: &TextureView) -> Option<gpui::Div> {
    use gpui::{div, prelude::*};
    let side = div().debug_selector(|| "pb-skin-dock".into()).flex_1();
    let side = side.min_w(gpui::px(280.)).min_h_48().flex();
    Some(side.child(v.dock.clone()?))
}
