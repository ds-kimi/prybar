use super::{layout, Sheet, Stage};
use crate::film::event::{fired, milli, Fired, Moment};
use crate::pose::posed;
use crate::{marker, Image};

impl Stage<'_> {
    /// Every take and view at each of `times`, in cells of `side` pixels.
    /// A `still` has the times along the trails instead of a dot on them.
    pub fn sheet<'t>(&self, times: &'t [f32], side: u32, still: bool) -> Result<Sheet<'t>, String> {
        let mut out = self.blank(times, side);
        for (k, (take, clock)) in self.takes.iter().zip(self.clocks).enumerate() {
            let events = fired(take, clock, times, self.range);
            for (i, events) in events.into_iter().enumerate() {
                let events = if still { Vec::new() } else { events };
                self.moment(&mut out, (k, i), events, still)?;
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
        still: bool,
    ) -> Result<(), String> {
        let (take, clock, t) = (&self.takes[k], &self.clocks[k], out.times[i]);
        let frame = clock.frame(t);
        let pose = posed(take.ir, self.scene, (Some(take.sequence), frame))?;
        let o = self.opts;
        // The focus is where the camera looks; its name would hide it.
        let asked = (&o.show[..], &o.marks[..], None);
        let (markers, _, note) = marker::resolve(take.ir, &pose.world, asked)?;
        let over = t > clock.seconds() + 0.5 / clock.fps;
        let (sequence, now) = (take.name.to_owned(), frame / clock.fps);
        let t = milli(now);
        #[rustfmt::skip]
        let m = Moment { sequence, t, frame, over, events };
        let now = (!still).then_some(now);
        for v in 0..self.views.len() {
            let line = k * self.views.len() + v;
            self.cell(out, (&pose, &markers, now), (&m, i, line))?;
        }
        if out.markers.is_empty() {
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
