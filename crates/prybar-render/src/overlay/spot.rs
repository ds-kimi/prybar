use glam::Vec3;
use serde::Serialize;

use super::Overlay;
use crate::marker::Marker;
use crate::Image;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Visible,
    /// Inside or behind the model from here; drawn as a hollow square.
    Hidden,
    /// Not in the picture.
    Outside,
}

/// Where one marker is in a view.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Spot {
    /// The marker's `id`.
    pub id: usize,
    /// Pixels of the whole image.
    pub x: f32,
    pub y: f32,
    pub state: State,
    /// Which way to look for one outside, such as `up left`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toward: Option<String>,
}

pub fn find(o: &Overlay, m: &Marker, img: &Image) -> Spot {
    let side = img.width as f32;
    let p = Vec3::from(m.position);
    let at = o.cam.project(p, side);
    let inside = at.is_some_and(|a| [a.x, a.y].iter().all(|v| (0.0..side).contains(v)));
    let state = match inside {
        false => State::Outside,
        true if covered(o, p) => State::Hidden,
        true => State::Visible,
    };
    let round = |v: f32| (v * 10.0).round() / 10.0;
    let (x, y) = at.map_or((0.0, 0.0), |a| (round(a.x), round(a.y)));
    Spot {
        id: m.id,
        x,
        y,
        state,
        toward: (!inside).then(|| toward(o, p)),
    }
}

/// Whether the model is in front of `p`. A point on a surface is not
/// covered by it, hence the slack.
fn covered(o: &Overlay, p: Vec3) -> bool {
    let side = o.depth.side as f32;
    let at = o.cam.project(p + o.cam.toward_eye * o.slack, side);
    at.is_some_and(|a| {
        let near = o.depth.depth_at(a.x as u32, a.y as u32);
        a.z > near
    })
}

fn toward(o: &Overlay, p: Vec3) -> String {
    let d = p - o.cam.center;
    let half = o.cam.span * 0.5;
    let word = |v: f32, minus, plus| match v {
        v if v < -half => minus,
        v if v > half => plus,
        _ => "",
    };
    let (v, h) = (
        word(d.dot(o.cam.up), "down", "up"),
        word(d.dot(o.cam.right), "left", "right"),
    );
    match format!("{v} {h}").trim() {
        "" => "behind the camera".to_owned(),
        s => s.to_owned(),
    }
}
