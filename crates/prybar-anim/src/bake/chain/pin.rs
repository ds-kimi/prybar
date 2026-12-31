use glam::DVec3;

use super::{held, Pin};
use crate::bake::key::eased;
use crate::math::Rigid;
use crate::spec::Ease;

impl Pin {
    pub fn holds(&self, t: f64) -> bool {
        self.from <= t && t < self.till
    }

    /// Where it wants its bone at `t`. `own` is where the bone is by
    /// itself, `taken` is what [`Pin::takes`] gave when it was taken.
    pub fn wants(&self, own: DVec3, taken: DVec3, world: &[Rigid], t: f64) -> DVec3 {
        let on = |to| held(to, world);
        let taken = self
            .to
            .map_or(own + taken, |to| on(to).pos + on(to).rot * taken);
        let goal = match (self.to, self.at) {
            (Some(to), Some(at)) => on(to).pos + on(to).rot * at,
            (Some(_), None) => return taken,
            (None, _) => own,
        };
        // Held from the start it is there from the start.
        if self.from <= 0.0 || t >= self.from + self.blend {
            return goal;
        }
        taken.lerp(goal, eased(Ease::InOut, (t - self.from) / self.blend))
    }

    /// `pos` on what holds it. Without that, how far it is from `own`: a bone
    /// that moves by itself is taken along, not kept back.
    pub fn takes(&self, pos: DVec3, own: DVec3, world: &[Rigid]) -> DVec3 {
        self.to.map_or(pos - own, |to| {
            let on = held(to, world);
            on.rot.conjugate() * (pos - on.pos)
        })
    }
}
