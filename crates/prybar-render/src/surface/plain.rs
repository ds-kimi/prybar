use std::sync::Arc;

use prybar_scene::material::Alpha;

use super::texture::{Texture, POINT_SAMPLE};
use super::{Surface, Surfaces};

const CLAY: [u8; 4] = [225, 225, 225, 255];

impl Surfaces {
    /// Every material in one light grey, so that only the shape shows.
    pub fn plain(&mut self) {
        let clay = Surface {
            texture: Some(Arc::new(Texture {
                w: 1,
                h: 1,
                flags: POINT_SAMPLE,
                rgba: CLAY.to_vec(),
            })),
            alpha: Alpha::Opaque,
        };
        for s in self.by_material.values_mut() {
            *s = clay.clone();
        }
    }
}
