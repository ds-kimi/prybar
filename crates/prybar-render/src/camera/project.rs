use glam::Vec3;

use super::Camera;
use crate::view::Axis;

impl Camera {
    /// Pixel position and depth (0 near, 1 far) of a model-space point in
    /// a picture of `side` pixels. It may lie outside the picture, or in
    /// front of the nearest vertex; `None` behind the camera.
    pub fn project(&self, p: Vec3, side: f32) -> Option<Vec3> {
        let c = self.view_proj * p.extend(1.0);
        if !(c.w > 1e-6 && c.is_finite()) {
            return None;
        }
        let (x, y) = (c.x / c.w * 0.5 + 0.5, 0.5 - c.y / c.w * 0.5);
        let at = Vec3::new(x * side, y * side, c.z / c.w);
        at.is_finite().then_some(at)
    }

    /// The model axes along the bottom and left edges of an exact view.
    pub fn edges(&self) -> Option<[Axis; 2]> {
        self.exact
            .then(|| [self.edge(self.right), self.edge(self.up)])
    }

    fn edge(&self, dir: Vec3) -> Axis {
        let i = dir.abs().max_position().min(2);
        let (mid, half) = (self.center[i], self.span * 0.5 * dir[i].signum());
        Axis {
            axis: ['x', 'y', 'z'][i],
            from: mid - half,
            to: mid + half,
        }
    }
}
