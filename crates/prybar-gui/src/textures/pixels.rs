//! Texture pixels into the BGRA image GPUI paints, through the channel
//! toggles: one channel alone shows as grey, as image editors do.

use std::sync::Arc;

use gpui::RenderImage;

use super::view::Shown;

/// Which of R, G, B and A the preview shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Channels(pub [bool; 4]);

impl Default for Channels {
    /// Colors without transparency: what most people want to see first.
    fn default() -> Self {
        Channels([true, true, true, false])
    }
}

impl Channels {
    /// Turns one channel on or off; the last one on stays on, since an
    /// all-black preview tells nothing.
    pub fn toggle(&mut self, i: usize) {
        let mut next = self.0;
        if let Some(c) = next.get_mut(i) {
            *c = !*c;
        }
        if next.contains(&true) {
            self.0 = next;
        }
    }
}

/// RGBA into BGRA. A single channel shows as grey; with alpha and colors
/// on, transparent texels let the background through.
pub fn image(img: prybar_vtf::Image, ch: Channels) -> Option<Arc<RenderImage>> {
    let [r, g, b, a] = ch.0;
    let alone = (ch.0.iter().filter(|c| **c).count() == 1)
        .then(|| ch.0.iter().position(|c| *c))
        .flatten();
    let keep = |on: bool, v: u8| if on { v } else { 0 };
    let mut px = img.rgba;
    for p in px.as_chunks_mut::<4>().0 {
        *p = match alone {
            Some(i) => [p[i], p[i], p[i], 255],
            None => [
                keep(b, p[2]),
                keep(g, p[1]),
                keep(r, p[0]),
                if a { p[3] } else { 255 },
            ],
        };
    }
    let buf = image::RgbaImage::from_raw(img.width, img.height, px)?;
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(buf)])))
}

/// The decoded pixels as the picture on screen.
pub fn shown(img: prybar_vtf::Image, ch: Channels) -> Result<Shown, String> {
    let (width, height) = (img.width, img.height);
    let image = image(img, ch).ok_or("Texture size does not match its data")?;
    Ok(Shown {
        image,
        width,
        height,
    })
}
