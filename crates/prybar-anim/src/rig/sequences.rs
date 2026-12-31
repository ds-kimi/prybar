use prybar_mdl::ir::ModelIr;
use prybar_scene::pose;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SequenceInfo {
    pub name: String,
    pub seconds: f64,
    pub frames: usize,
    pub fps: f32,
    #[serde(rename = "loop")]
    pub looping: bool,
    /// Added onto another pose, so it cannot be a base.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub layer: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub activity: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<EventInfo>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EventInfo {
    pub t: f64,
    pub id: i32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub options: String,
}

pub fn all(ir: &ModelIr) -> Vec<SequenceInfo> {
    let round = |v: f64| (v * 1e3).round() / 1e3;
    let one = |(i, s): (usize, &prybar_mdl::ir::Sequence)| {
        let anim = pose::animation(ir, i);
        let (frames, fps) = anim.map_or((0, 0.0), |a| (a.frames.len(), pose::rate(a)));
        let seconds = match frames {
            0 | 1 => 0.0,
            n => (n - 1) as f64 / f64::from(fps),
        };
        let event = |e: &prybar_mdl::ir::Event| EventInfo {
            t: round(f64::from(e.cycle) * seconds),
            id: e.event,
            name: e.name.clone(),
            options: e.options.clone(),
        };
        SequenceInfo {
            name: s.name.clone(),
            seconds: round(seconds),
            frames,
            fps,
            looping: s.flags & 1 != 0,
            layer: pose::layer(ir, i).is_some(),
            activity: s.activity_name.clone(),
            events: s.events.iter().map(event).collect(),
        }
    };
    ir.sequences.iter().enumerate().map(one).collect()
}
