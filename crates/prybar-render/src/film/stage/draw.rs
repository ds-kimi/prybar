use super::{layout, Kind, Sheet, Stage};
use crate::film::event::{milli, nearest, recent, Fired, Moment};
use crate::pose::posed;
use crate::{marker, Image};

impl Stage<'_> {
    /// Every take and view at each of `times`, in cells of `side` pixels.
    pub fn sheet<'t>(&self, times: &'t [f32], side: u32, kind: Kind) -> Result<Sheet<'t>, String> {
        let mut out = self.blank(times, side);
        for (k, (take, clock)) in self.takes.iter().zip(self.clocks).enumerate() {
            let events = match kind {
                Kind::Still => vec![Vec::new(); times.len()],
                Kind::Strip => nearest((take, clock), times, self.range),
                Kind::Frame => times.iter().map(|t| recent((take, clock), *t)).collect(),
            };
            for (i, events) in events.into_iter().enumerate() {
                self.moment(&mut out, (k, i), events, kind)?;
            }
        }
        Ok(out)
    }

    /// Take `k` at time `i`, from every view.
    fn moment(
        &self,
        out: &mut Sheet,
        (k, i): (usize, usize),
        events: Vec<Fired>,
        kind: Kind,
    ) -> Result<(), String> {
        let (take, clock, t) = (&self.takes[k], &self.clocks[k], out.times[i]);
        let frame = clock.frame(t);
        let pose = posed(take.ir, self.scene, (Some(take.sequence), frame))?;
        let o = self.opts;
        // The focus is where the camera looks; its name would hide it.
        let marks = self.marks.at(&pose.world);
        let asked = (&o.show[..], &marks[..], None);
        let (markers, _, note) = marker::resolve(take.ir, &pose.world, asked)?;
        let over = t > clock.seconds() + 0.5 / clock.fps;
        let (sequence, now) = (take.name.to_owned(), frame / clock.fps);
        let t = milli(now);
        #[rustfmt::skip]
        let m = Moment { sequence, t, frame, over, events };
        let now = (kind != Kind::Still).then_some(now);
        for v in 0..self.views.len() {
            let line = k * self.views.len() + v;
            self.cell(out, (&pose, &markers, now), (&m, i, line))?;
        }
        if i == 0 && k + 1 == self.takes.len() {
            (out.markers, out.note) = (markers, note);
        }
        Ok(())
    }

    fn blank<'t>(&self, times: &'t [f32], side: u32) -> Sheet<'t> {
        let (cols, rows) = layout(times.len(), self.takes.len() * self.views.len());
        Sheet {
            image: Image::filled(cols * side, rows * side, self.opts.background),
            views: Vec::new(),
            markers: Vec::new(),
            note: None,
            times,
            cols,
            side,
        }
    }
}
