use prybar_render::{Background, Film, Options};

use super::{lift, shoot};
use crate::small;

fn gif() -> Film {
    Film {
        gif: true,
        ..Film::default()
    }
}

/// Every frame, for as long as the sequence lasts plus the hold at its end.
#[test]
fn a_gif_plays_at_the_right_speed() {
    let o = Options {
        background: Background::Solid([176, 196, 222, 255]),
        ..small()
    };
    let file = shoot(&lift(), &gif(), &o).unwrap().gif.unwrap();
    let mut d = gif::DecodeOptions::new().read_info(&file[..]).unwrap();
    assert_eq!((d.width(), d.height()), (64, 64));
    let (mut delays, mut last) = (Vec::new(), Vec::new());
    let mut changed = 0;
    while let Some(f) = d.read_next_frame().unwrap() {
        delays.push(f.delay);
        changed += usize::from(last != *f.buffer);
        last = f.buffer.to_vec();
    }
    assert_eq!((delays.len(), changed), (11, 11));
    assert_eq!(delays.iter().sum::<u16>(), 110 + 50);
}

/// Fast sequences skip frames, as players slow down very short delays.
#[test]
fn a_fast_gif_keeps_its_length() {
    let mut ir = lift();
    ir.animations[0].fps = 100.0;
    let file = shoot(&ir, &gif(), &small()).unwrap().gif.unwrap();
    let mut d = gif::DecodeOptions::new().read_info(&file[..]).unwrap();
    let mut delays = Vec::new();
    while let Some(f) = d.read_next_frame().unwrap() {
        delays.push(f.delay);
    }
    // Frames 0, 3, 6, 9 and the last, which stays.
    assert_eq!(delays, [3, 3, 3, 2, 51]);
}

/// The sound at 0.52 s is written from then on for a while, not all along.
#[test]
fn a_gif_names_an_event_when_it_fires() {
    let o = Options {
        size: 256,
        ..small()
    };
    let file = shoot(&lift(), &gif(), &o).unwrap().gif.unwrap();
    let mut d = gif::DecodeOptions::new();
    d.set_color_output(gif::ColorOutput::RGBA);
    let mut d = d.read_info(&file[..]).unwrap();
    let mut written = Vec::new();
    while let Some(f) = d.read_next_frame().unwrap() {
        let yellow = |p: &[u8]| p[0] > 200 && p[1] > 180 && p[2] < 120;
        written.push(f.buffer.chunks(4).filter(|p| yellow(p)).count() > 50);
    }
    let when: Vec<usize> = (0..written.len()).filter(|i| written[*i]).collect();
    assert_eq!(when, [5, 6, 7, 8, 9]);
}
