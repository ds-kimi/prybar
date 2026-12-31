use super::{Sheet, Stage};
use crate::film::captions::{captions, legend};
use crate::film::Moment;
use crate::marker::Marker;
use crate::overlay::On;
use crate::pose::Posed;
use crate::raster::Mesh;
use crate::report::View;
use crate::{sheet, Image};

impl Stage<'_> {
    /// One take from one view: `line` counts through the views of every take.
    pub(super) fn cell(
        &self,
        out: &mut Sheet,
        (pose, markers, now): (&Posed, &[Marker], Option<f32>),
        (m, i, line): (&Moment, usize, usize),
    ) -> Result<(), String> {
        let (take, view) = (line / self.views.len(), line % self.views.len());
        // Cells are small and the sheet is often shown scaled down.
        let unit = (out.side / 190).max(1);
        let chars = ((out.side / unit).saturating_sub(1) / 6) as usize;
        let first = out.times.len() == 1 || (i as u32).is_multiple_of(out.cols);
        let legend = first.then(|| legend(self, (take, view), chars));
        let on = On {
            markers,
            captions: &captions(m, chars),
            legend: &legend.unwrap_or_default(),
            trails: self.trails.get(take).map_or(&[], |t| t),
            now,
            unit: Some(unit as i32),
        };
        let (scene, vertices) = (self.scene, &pose.vertices[..]);
        let mesh = Mesh { scene, vertices };
        let (shot, cam) = &self.views[view];
        let seen = (cam, shot, self.opts);
        let (img, mut v) = sheet::one(mesh, self.surfaces, seen, (out.side, on))?;
        v.moment = Some(m.clone());
        out.put(&img, v, self.place(out, i, line));
        Ok(())
    }

    /// Pixels from the corner of the sheet. A single moment has its lines
    /// side by side.
    fn place(&self, out: &Sheet, i: usize, line: usize) -> (u32, u32) {
        let lines = (self.takes.len() * self.views.len()) as u32;
        let (cols, i, line) = (out.cols, i as u32, line as u32);
        let (x, y) = match out.times.len() {
            1 => (line % cols, line / cols),
            _ => (i % cols, i / cols * lines + line),
        };
        (x * out.side, y * out.side)
    }
}

impl Sheet<'_> {
    fn put(&mut self, img: &Image, mut v: View, (x, y): (u32, u32)) {
        self.image.blit(img, x, y);
        v.place(x, y);
        self.views.push(v);
    }
}
