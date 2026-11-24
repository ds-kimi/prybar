use prybar_mdl::ir::Flex;

/// Weight of one flex for a vertex on `side` (0 = left, 255 = right):
/// each desc weight goes through the flex's target ramp, then a stereo
/// flex blends its left and right results; a mono one (no partner) uses
/// its own.
pub fn weight(weights: &[f32], flex: &Flex, side: u8) -> f32 {
    let at = |d: i32| {
        let w = usize::try_from(d)
            .ok()
            .and_then(|d| weights.get(d))
            .copied();
        ramp(flex.targets, w.filter(|w| w.is_finite()).unwrap_or(0.0))
    };
    if flex.partner <= 0 {
        return at(flex.desc);
    }
    let s = f32::from(side) / 255.0;
    at(flex.desc) * (1.0 - s) + at(flex.partner) * s
}

/// The engine's flex ramp: 0 outside `targets[0]..targets[3]`, rising to
/// 1 at `targets[1]`, flat to `targets[2]`, falling back to 0. Split and
/// combo flexes share one desc and only differ by these targets. Broken
/// (non-finite) targets weigh 0 so they never switch a flex on.
pub fn ramp(t: [f32; 4], w: f32) -> f32 {
    if !t.iter().all(|c| c.is_finite()) {
        return 0.0;
    }
    let r = if w <= t[0] || w >= t[3] {
        0.0
    } else if w < t[1] {
        (w - t[0]) / (t[1] - t[0])
    } else if w > t[2] {
        (t[3] - w) / (t[3] - t[2])
    } else {
        1.0
    };
    if r.is_finite() {
        r.clamp(0.0, 1.0)
    } else {
        0.0
    }
}
