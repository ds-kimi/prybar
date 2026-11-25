use crate::Background;

/// 8-bit straight RGBA, rows top to bottom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Image {
    pub fn filled(width: u32, height: u32, bg: Background) -> Self {
        let px = match bg {
            Background::Transparent => [0; 4],
            Background::Solid(c) => c,
        };
        let n = width as usize * height as usize;
        Self {
            width,
            height,
            rgba: px.repeat(n),
        }
    }

    /// The image as a PNG file.
    pub fn png(&self) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        let mut enc = png::Encoder::new(&mut out, self.width, self.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        let mut writer = enc.write_header().map_err(|e| e.to_string())?;
        writer
            .write_image_data(&self.rgba)
            .map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
        Ok(out)
    }

    /// Averages `ss` x `ss` blocks of a square buffer. Color is weighted
    /// by alpha so edges against a transparent background do not darken.
    pub(crate) fn downsample(color: &[[u8; 4]], side: u32, ss: u32) -> Self {
        let (side, ss) = (side as usize, ss.max(1) as usize);
        let out = side / ss;
        let mut rgba = Vec::with_capacity(out * out * 4);
        for oy in 0..out {
            for ox in 0..out {
                let (mut sum, mut alpha) = ([0u32; 3], 0u32);
                for y in oy * ss..(oy + 1) * ss {
                    for p in &color[y * side + ox * ss..y * side + (ox + 1) * ss] {
                        let a = u32::from(p[3]);
                        (0..3).for_each(|c| sum[c] += u32::from(p[c]) * a);
                        alpha += a;
                    }
                }
                let c = |i: usize| sum[i].checked_div(alpha).unwrap_or(0) as u8;
                rgba.extend([c(0), c(1), c(2), (alpha / (ss * ss) as u32) as u8]);
            }
        }
        let n = out as u32;
        Self {
            width: n,
            height: n,
            rgba,
        }
    }

    /// Copies `cell` in with its top-left corner at `(x, y)`, clipped.
    pub(crate) fn blit(&mut self, cell: &Image, x: u32, y: u32) {
        let (w, cw) = (self.width as usize, cell.width as usize);
        let width = cw.min(w.saturating_sub(x as usize));
        for row in 0..cell.height.min(self.height.saturating_sub(y)) as usize {
            let at = ((y as usize + row) * w + x as usize) * 4;
            let from = row * cw * 4;
            self.rgba[at..at + width * 4].copy_from_slice(&cell.rgba[from..from + width * 4]);
        }
    }
}
