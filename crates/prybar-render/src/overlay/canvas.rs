use crate::raster::over;
use crate::Image;

/// A picture to draw on, in whole pixels; anything outside is dropped.
pub struct Canvas<'a> {
    img: &'a mut Image,
    pub side: i32,
    /// Thickness of a stroke and of a letter's dots: grows with the
    /// picture, as a large one is shown scaled down.
    pub unit: i32,
}

impl<'a> Canvas<'a> {
    /// `unit` when the picture is a part of a larger one.
    pub fn new(img: &'a mut Image, unit: Option<i32>) -> Self {
        let side = img.width.min(img.height) as i32;
        let unit = unit.unwrap_or((side + 150) / 300).max(1);
        Self { img, side, unit }
    }

    pub fn dot(&mut self, x: i32, y: i32, c: [u8; 4]) {
        if (0..self.side).contains(&x) && (0..self.side).contains(&y) {
            let at = (y as usize * self.img.width as usize + x as usize) * 4;
            if let Some(px) = self.img.rgba.get_mut(at..at + 4) {
                let mut now = [px[0], px[1], px[2], px[3]];
                over(&mut now, c);
                px.copy_from_slice(&now);
            }
        }
    }

    /// `w` by `h` pixels from the top-left corner `(x, y)`.
    pub fn rect(&mut self, (x, y): (i32, i32), (w, h): (i32, i32), c: [u8; 4]) {
        let clip = |v: i32| v.clamp(0, self.side);
        let (x0, x1) = (clip(x), clip(x.saturating_add(w)));
        let (y0, y1) = (clip(y), clip(y.saturating_add(h)));
        for y in y0..y1 {
            for x in x0..x1 {
                self.dot(x, y, c);
            }
        }
    }
}
