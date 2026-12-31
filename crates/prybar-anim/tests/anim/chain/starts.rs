use super::rope::{frames, made, rope};
use glam::Vec3;

const ENDS: &str = "\"from\": \"rope0\", \"to\"";

/// Nothing holds it, so it cannot have hung there: it falls from its pose.
#[test]
fn free_it_starts_where_it_is() {
    let (ir, first) = rope(8);
    let ask = format!("\"seconds\": 1, \"chain\": [{{{ENDS}: \"rope7\", \"pins\": []}}]");
    let all = frames(&ir, &made(&ir, &ask), first);
    assert!(all[0][0].0.distance(Vec3::new(0.0, -12.0, 10.0)) < 0.01);
    assert!(all[15][0].0.z < 0.0);
}

/// Long and light it takes its time, but is at rest at the start.
#[test]
fn a_slow_one_is_at_rest_too() {
    let (ir, first) = rope(64);
    for rest in ["\"gravity\": 0.1", "\"damping\": 1"] {
        let ask = format!("\"seconds\": 1, \"chain\": [{{{ENDS}: \"rope63\", {rest}}}]");
        let all = frames(&ir, &made(&ir, &ask), first);
        let moved = all[0][63].0.distance(all[30][63].0);
        assert!(
            moved < 1.0 && all[0][63].0.z < -115.0,
            "{rest}: {moved} {}",
            all[0][63].0
        );
    }
}

/// Most of it piles up on the floor, none of it below.
#[test]
fn a_pile_stays_on_the_floor() {
    let (ir, first) = rope(31);
    let ask = format!(
        "\"seconds\": 1, \"chain\": [{{{ENDS}: \"rope30\", \"floor\": 0}}], \"keys\": [\
         {{\"t\": 0.4, \"bone\": \"rope0\", \"move\": [4, 3, -7]}}, \
         {{\"t\": 0.8, \"bone\": \"rope0\", \"move\": [-4, 0, 8]}}]"
    );
    for (f, row) in frames(&ir, &made(&ir, &ask), first).iter().enumerate() {
        let low = row.iter().map(|b| b.0.z).fold(f32::MAX, f32::min);
        assert!(low > -0.01, "frame {f}: {low}");
    }
}
