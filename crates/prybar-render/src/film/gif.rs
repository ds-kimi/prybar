use std::borrow::Cow;

use color_quant::NeuQuant;
use gif::{Encoder, Frame, Repeat};

use super::stage::{layout, Kind, Stage};
use crate::Image;

/// Pixels across the whole picture, and one cell of it.
const WIDTH: u32 = 800;
const CELL: u32 = 400;
/// Frames the colors are taken from.
const SAMPLES: usize = 5;

/// The film as an animated GIF: every take and view side by side, each
/// frame at its time with its delay. One palette for all of it, so colors
/// do not flicker.
pub fn gif(stage: &Stage, times: &[(f32, u16)]) -> Result<Vec<u8>, String> {
    let (cols, rows) = layout(1, stage.takes.len() * stage.views.len());
    let side = (WIDTH / cols).min(CELL).min(stage.opts.size);
    let draw = |t: f32| Ok::<_, String>(solid(stage.sheet(&[t], side, Kind::Frame)?.image));
    let mut some = Vec::new();
    for i in 0..SAMPLES {
        some.extend(draw(times[(times.len() - 1) * i / (SAMPLES - 1)].0)?);
    }
    let colors = NeuQuant::new(10, 256, &some);
    drop(some);
    let (w, h) = ((cols * side) as u16, (rows * side) as u16);
    let mut out = Vec::new();
    let failed = |e: gif::EncodingError| format!("GIF: {e}");
    let mut enc = Encoder::new(&mut out, w, h, &colors.color_map_rgb()).map_err(failed)?;
    enc.set_repeat(Repeat::Infinite).map_err(failed)?;
    let mut known = vec![None; 1 << 18];
    for (t, delay) in times {
        let frame = Frame {
            width: w,
            height: h,
            delay: *delay,
            buffer: Cow::Owned(indexed(&draw(*t)?, &colors, &mut known)),
            ..Frame::default()
        };
        enc.write_frame(&frame).map_err(failed)?;
    }
    drop(enc);
    Ok(out)
}

/// RGBA over white: a GIF has no half transparent pixels.
fn solid(img: Image) -> Vec<u8> {
    let mut rgba = img.rgba;
    for p in rgba.as_chunks_mut::<4>().0 {
        let a = u32::from(p[3]);
        for c in &mut p[..3] {
            *c = ((u32::from(*c) * a + 255 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    rgba
}

/// The palette's color for every pixel. `known` keeps those looked up, by
/// the upper six bits of each channel.
fn indexed(rgba: &[u8], colors: &NeuQuant, known: &mut [Option<u8>]) -> Vec<u8> {
    let one = |p: &[u8; 4]| {
        let key = p[..3].iter().fold(0, |k, c| k << 6 | usize::from(c >> 2));
        *known[key].get_or_insert_with(|| colors.index_of(p) as u8)
    };
    rgba.as_chunks::<4>().0.iter().map(one).collect()
}
