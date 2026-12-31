use std::fmt::Write;

use super::{Beats, Part, Span};

/// The table, for people and for agents that read text.
pub fn text(b: &Beats) -> String {
    let looping = if b.looping { ", loops" } else { "" };
    let returns = if b.returns { ", ends as it starts" } else { "" };
    let mut s = format!(
        "{}: {} s, {} frames at {:.0} a second{looping}{returns}\n",
        b.sequence, b.seconds, b.frames, b.fps
    );
    b.parts.iter().for_each(|p| part(&mut s, p));
    rest(&mut s, b);
    s
}

/// Who holds what, pauses and events.
fn rest(s: &mut String, b: &Beats) {
    for g in &b.held {
        let _ = writeln!(
            s,
            "{}  {} held by {}, {} units apart",
            when(&g.span),
            g.part,
            g.by,
            g.distance
        );
    }
    for p in &b.pauses {
        let _ = writeln!(s, "{}  nothing moves", when(p));
    }
    if let Some(p) = &b.settle {
        let _ = writeln!(s, "{}  settles: all but still to the end", when(p));
    }
    for e in &b.events {
        let what = format!("{} {} {}", e.event.id, e.event.name, e.event.options);
        let _ = writeln!(
            s,
            "{:>6.2} s  f{} {:.0}%  event {what}",
            e.event.t,
            e.frame,
            e.share * 100.0
        );
    }
}

fn when(p: &Span) -> String {
    let ([a, b], [x, y]) = (p.frames, p.share.map(|s| s * 100.0));
    format!(
        "{:>6.2} to {:.2} s  f{a}-{b}  {x:.0}-{y:.0}%",
        p.from, p.till
    )
}

fn part(s: &mut String, p: &Part) {
    let on =
        p.on.as_ref()
            .map(|o| format!(" on {o}"))
            .unwrap_or_default();
    let with = match p.with.is_empty() {
        true => String::new(),
        false => format!(" (with {})", p.with.join(", ")),
    };
    let _ = writeln!(s, "{}{on}{with}", p.bone);
    for b in &p.beats {
        let away = format!(
            "then {} units, {} degrees from the start",
            b.away, b.away_degrees
        );
        let what = match b.hold {
            true => "holds".to_owned(),
            false => format!("moves {} units, turns {} degrees", b.units, b.degrees),
        };
        let pace = b.pace.map_or(String::new(), |p| {
            let [fastest, even] = [p.fastest, p.even].map(|v| v * 100.0);
            format!("; fastest at {fastest:.0}%, near that speed for {even:.0}%")
        });
        let _ = writeln!(s, "{}  {what}; {away}{pace}", when(&b.span));
    }
}
