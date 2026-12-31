//! Positions drawn on a finished picture: ruler, markers and labels.
//! Drawn after the picture is averaged down, so lines and text stay
//! sharp, and over the model, so a point inside it can still be seen.

mod canvas;
mod font;
mod glyph;
mod heading;
mod label;
mod line;
mod ruler;
mod spot;
mod text;
mod trail;

pub use heading::heading;
pub use spot::{Spot, State};
pub use text::{Caption, MAX_CHARS, WHITE};
pub use trail::color as trail_color;

use canvas::Canvas;
use label::Labels;

use crate::camera::Camera;
use crate::film::Trail;
use crate::marker::Marker;
use crate::raster::Target;
use crate::Image;

/// Up to this many markers carry their name, more carry their number.
const NAMED_UP_TO: usize = 16;

/// What goes on top of one view.
#[derive(Clone, Copy, Default)]
pub struct On<'a> {
    pub markers: &'a [Marker],
    /// Lines in the corner, the view's name first.
    pub captions: &'a [Caption],
    /// The same at the bottom.
    pub legend: &'a [Caption],
    pub trails: &'a [Trail],
    /// Where to mark the trails; `None` writes the times along them.
    pub now: Option<f32>,
    /// Dots of a letter, else as the size of the view asks.
    pub unit: Option<i32>,
}

/// One view and what to draw on it.
pub struct Overlay<'a> {
    pub cam: &'a Camera,
    /// The view's depth, to tell what the model hides.
    pub depth: &'a Target,
    pub on: On<'a>,
    pub ruler: bool,
    /// How far off a surface still counts as on it.
    pub slack: f32,
}

/// Draws over one square view and says where each marker landed.
pub fn draw(img: &mut Image, o: &Overlay) -> Vec<Spot> {
    let spots: Vec<Spot> = o.on.markers.iter().map(|m| spot::find(o, m, img)).collect();
    let mut c = Canvas::new(img, o.on.unit);
    heading::bars(&mut c, o.cam);
    let mut labels = Labels::default();
    for (lines, bottom) in [(o.on.captions, false), (o.on.legend, true)] {
        let boxes = text::boxes(&c, lines, bottom);
        boxes.into_iter().for_each(|r| labels.take(r));
    }
    if let (true, Some(edges)) = (o.ruler, o.cam.edges()) {
        ruler::draw(&mut c, &edges, &mut labels);
    }
    for t in o.on.trails.iter().enumerate() {
        trail::path(&mut c, o.cam, t, o.on.now);
    }
    for m in o.on.markers {
        glyph::lines(&mut c, o.cam, m);
    }
    for (m, s) in o.on.markers.iter().zip(&spots) {
        glyph::point(&mut c, m.kind, s);
    }
    text::captions(&mut c, o.on.captions, false);
    text::captions(&mut c, o.on.legend, true);
    // Every point first, so that no label covers another's.
    spots.iter().for_each(|s| labels.keep(c.unit, s));
    names(&mut c, o, (&spots, &mut labels));
    spots
}

/// Each marker's name, or its number when there are many, and the times
/// along the trails.
fn names(c: &mut Canvas, o: &Overlay, (spots, labels): (&[Spot], &mut Labels)) {
    // As short as the numbers would be: nothing to win with those.
    let short = o.on.markers.iter().all(|m| m.name.len() <= 3);
    let names = short || o.on.markers.len() <= NAMED_UP_TO;
    for (m, s) in o.on.markers.iter().zip(spots) {
        if s.state != State::Outside {
            let number = m.id.to_string();
            let name = if names { &m.name } else { &number };
            labels.put(c, (s.x, s.y), (name, glyph::color(m.kind)));
        }
    }
    let still = o.on.trails.iter().filter(|_| o.on.now.is_none());
    for t in still.enumerate() {
        trail::times(c, o.cam, t, labels);
    }
}
