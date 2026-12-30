//! Positions drawn on a finished picture: ruler, markers and labels.
//! Drawn after the picture is averaged down, so lines and text stay
//! sharp, and over the model, so a point inside it can still be seen.

mod canvas;
mod font;
mod glyph;
mod label;
mod line;
mod ruler;
mod spot;
mod text;

pub use spot::{Spot, State};

use canvas::Canvas;
use label::Labels;

use crate::camera::Camera;
use crate::marker::Marker;
use crate::raster::Target;
use crate::Image;

/// Up to this many markers carry their name, more carry their number.
const NAMED_UP_TO: usize = 16;

/// One view and what to draw on it.
pub struct Overlay<'a> {
    pub cam: &'a Camera,
    /// The view's depth, to tell what the model hides.
    pub depth: &'a Target,
    pub markers: &'a [Marker],
    pub ruler: bool,
    /// The view's name, written in its corner.
    pub title: Option<&'a str>,
    /// How far off a surface still counts as on it.
    pub slack: f32,
}

/// Draws over one square view and says where each marker landed.
pub fn draw(img: &mut Image, o: &Overlay) -> Vec<Spot> {
    let spots: Vec<Spot> = o.markers.iter().map(|m| spot::find(o, m, img)).collect();
    let mut c = Canvas::new(img);
    let mut labels = Labels::default();
    let title = o.title.map(|t| caption(o.cam, t));
    if let Some(t) = &title {
        labels.take(text::title_box(&c, t));
    }
    if let (true, Some(edges)) = (o.ruler, o.cam.edges()) {
        ruler::draw(&mut c, &edges, &mut labels);
    }
    for m in o.markers {
        glyph::lines(&mut c, o.cam, m);
    }
    for (m, s) in o.markers.iter().zip(&spots) {
        glyph::point(&mut c, m.kind, s);
    }
    if let Some(t) = &title {
        text::title(&mut c, t);
    }
    // Every point first, so that no label covers another's.
    spots.iter().for_each(|s| labels.keep(c.unit, s));
    names(&mut c, o.markers, (&spots, &mut labels));
    spots
}

/// Each marker's name, or its number when there are many.
fn names(c: &mut Canvas, markers: &[Marker], (spots, labels): (&[Spot], &mut Labels)) {
    let names = markers.len() <= NAMED_UP_TO;
    for (m, s) in markers.iter().zip(spots) {
        if s.state != State::Outside {
            let number = m.id.to_string();
            let name = if names { &m.name } else { &number };
            labels.put(c, (s.x, s.y), (name, glyph::color(m.kind)));
        }
    }
}

/// `from +x  right +Y  up +Z`: with the axes on the picture nobody has
/// to guess whether it is mirrored.
fn caption(cam: &Camera, title: &str) -> String {
    use crate::view::signed;
    match cam.exact {
        true => format!(
            "from {title}  right {}  up {}",
            signed(cam.right),
            signed(cam.up)
        ),
        false => title.to_owned(),
    }
}
