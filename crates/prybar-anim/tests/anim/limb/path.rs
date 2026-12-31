use glam::Vec3;

use super::body::{body, made, path, GUN, LEFT};

/// The tip of a blade goes through the places given, evenly, though the
/// blade turns on the way; with a hand below it all the same.
#[test]
fn a_tip_goes_through_places() {
    let ir = body();
    let way = "\"point\": [0, 0, 5], \"through\": [[4, -8, 6], [-2, -9, 7]], \"ease\": \"linear\"";
    let ask = [
        format!(
            "\"keys\": [{{\"t\": 1, \"bone\": \"gun\", \"at\": [-4, -10, 1], {way}, \
             \"turn\": {{\"axis\": \"y\", \"deg\": 70}}}}]"
        ),
        format!(
            "\"reach\": [{{\"bone\": \"L Hand\", \"at\": [-2, -10, 1], {way}, \"from\": 1, \
             \"blend\": 1, \"turn\": {{\"axis\": \"y\", \"deg\": 40}}}}]"
        ),
    ];
    for (ask, bone) in ask.iter().zip([GUN, LEFT[2]]) {
        let b = made(&ir, &format!("\"seconds\": 1, \"fps\": 60, {ask}")).unwrap();
        assert!(b.warnings.is_empty(), "{:?}", b.warnings);
        let tips: Vec<Vec3> = path(&ir, &b, bone)
            .iter()
            .map(|p| p.0 + p.1 * Vec3::Z * 5.0)
            .collect();
        for place in [Vec3::new(4.0, -8.0, 6.0), Vec3::new(-2.0, -9.0, 7.0)] {
            let near = tips.iter().map(|t| t.distance(place));
            assert!(
                near.fold(f32::INFINITY, f32::min) < 0.3,
                "{place}: {tips:?}"
            );
        }
        let steps: Vec<f32> = tips.windows(2).map(|w| w[0].distance(w[1])).collect();
        let (low, high) = steps
            .iter()
            .fold((9.0f32, 0.0f32), |a, s| (a.0.min(*s), a.1.max(*s)));
        assert!(high - low < high * 0.1, "{low} to {high}");
    }
}
