use super::event::Moment;
use super::stage::Stage;
use crate::overlay::{heading, trail_color, Caption, MAX_CHARS, WHITE};

const EVENT: [u8; 4] = [255, 225, 40, 255];
/// More would hide the model; the report has all.
const EVENTS: usize = 3;

/// The time of a cell and its events, in at most `chars` letters a line.
pub fn captions(m: &Moment, chars: usize) -> Vec<Caption> {
    let end = if m.over { " (over)" } else { "" };
    let mut out = vec![(format!("{:.2}s f{}{end}", m.t, m.frame), WHITE)];
    for e in m.events.iter().take(EVENTS) {
        out.push((short(&format!("{:.2} {}", e.t, e.event), chars), EVENT));
    }
    if m.events.len() > EVENTS {
        out.push((format!("+{} more", m.events.len() - EVENTS), EVENT));
    }
    out
}

/// What a row shows, for its first cell: at the bottom, as the head of a
/// body is worth more than its feet.
pub fn legend(s: &Stage, (take, view): (usize, usize), chars: usize) -> Vec<Caption> {
    let mut out = Vec::new();
    if s.takes.len() > 1 {
        out.push((short(s.takes[take].name, chars), WHITE));
    }
    if let (false, Some((shot, cam))) = (s.opts.views.is_empty(), s.views.get(view)) {
        out.push((heading(cam, shot.angle.name()), WHITE));
    }
    for (i, t) in s.trails.get(take).into_iter().flatten().enumerate() {
        out.push((short(&t.name, chars), trail_color(i)));
    }
    out
}

/// Cut in the middle: names differ at their end, times stand in front.
fn short(s: &str, chars: usize) -> String {
    let chars = chars.min(MAX_CHARS);
    let all: Vec<char> = s.chars().collect();
    if all.len() <= chars || chars < 8 {
        return s.to_owned();
    }
    let (head, tail) = (&all[..5], &all[all.len() - (chars - 7)..]);
    head.iter().chain(&['.', '.']).chain(tail).collect()
}
