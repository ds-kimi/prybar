use super::clock::Clock;

/// Browsers play faster GIFs at a tenth of the speed.
const GIF_FPS: f32 = 34.0;
/// Enough for 20 s at 30 frames; longer ones skip frames.
const GIF_FRAMES: f32 = 600.0;

/// First and last whole frame between two times; one frame at least.
pub fn frames((from, till): (f32, f32), c: &Clock) -> (f32, f32) {
    let first = (from * c.fps - 0.01).ceil().clamp(0.0, c.last);
    let last = (till * c.fps + 0.01).floor().clamp(0.0, c.last);
    match first > last {
        true => (c.frame(from), c.frame(from)),
        false => (first, last),
    }
}

/// The take with the most frames a second sets the times.
fn finest(clocks: &[Clock], range: (f32, f32)) -> (f32, f32, f32) {
    let long = |c: &&Clock| c.seconds() + 0.01 >= range.1;
    let fine = clocks
        .iter()
        .filter(long)
        .max_by(|a, b| a.fps.total_cmp(&b.fps));
    let c = fine.or(clocks.first()).copied().unwrap_or(Clock {
        fps: 30.0,
        last: 0.0,
    });
    let (first, last) = frames(range, &c);
    (first, last, c.fps)
}

/// `n` even times, on frames; fewer when there are fewer frames.
pub fn even(range: (f32, f32), clocks: &[Clock], n: u32) -> Vec<f32> {
    let (first, last, fps) = finest(clocks, range);
    let n = (n as f32).min(last - first + 1.0).max(1.0);
    let step = if n > 1.0 {
        (last - first) / (n - 1.0)
    } else {
        0.0
    };
    let at = |i: usize| (first + (i as f32 * step).round()) / fps;
    (0..n as usize).map(at).collect()
}

/// The times of a GIF, and its delays in hundredths of a second. These are
/// rounded so that the sum stays right.
pub fn gif(range: (f32, f32), clocks: &[Clock]) -> Vec<(f32, u16)> {
    let (first, last, fps) = finest(clocks, range);
    let skip = (fps / GIF_FPS)
        .ceil()
        .max(((last - first + 1.0) / GIF_FRAMES).ceil());
    let count = ((last - first) / skip).ceil() as usize;
    let mut shown: Vec<f32> = (0..count).map(|i| first + i as f32 * skip).collect();
    // The last frame is always there, and the time it ends at closes the list.
    shown.extend([last, last + 1.0]);
    let start = |f: f32| ((f - first) / fps * 100.0).round();
    let one = |two: &[f32]| {
        // The end stays for half a second before it starts again.
        let hold = if two[0] == last { 50.0 } else { 0.0 };
        let delay = start(two[1]) - start(two[0]) + hold;
        (two[0] / fps, delay.clamp(2.0, 60000.0) as u16)
    };
    shown.windows(2).map(one).collect()
}
