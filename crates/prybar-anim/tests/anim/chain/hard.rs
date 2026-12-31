use super::rope::{made, rope};
use crate::limb::body::path;

/// The limits of every number at once, pulled around fast: it stays within
/// its length and nothing flies off.
#[test]
fn it_never_blows_up() {
    let (ir, first) = rope(64);
    let ends = "\"from\": \"rope0\", \"to\": \"rope63\"";
    for (fps, rest) in [
        (120, "\"stiffness\": 1, \"damping\": 0, \"gravity\": 10"),
        (1, "\"stiffness\": 1, \"damping\": 1, \"gravity\": -10"),
        (
            7,
            "\"damping\": 0, \"gravity\": 10, \"floor\": 9, \"start\": \"base\"",
        ),
    ] {
        let b = made(
            &ir,
            &format!(
                "\"seconds\": 3, \"fps\": {fps}, \"chain\": [{{{ends}, {rest}}}], \"keys\": [\
                 {{\"t\": 1, \"bone\": \"rope0\", \"ease\": \"hold\", \"at\": [500, 0, 0]}}, \
                 {{\"t\": 2, \"bone\": \"rope0\", \"turn\": {{\"axis\": \"y\", \"deg\": 900}}}}]"
            ),
        );
        let (start, end) = (path(&ir, &b, first), path(&ir, &b, first + 63));
        for (a, b) in start.iter().zip(&end) {
            assert!(a.0.distance(b.0) < 126.0 * 1.01, "{rest}: {} {}", a.0, b.0);
        }
    }
}

/// The same numbers on every system, for limbs too.
#[test]
fn the_same_everywhere() {
    let (ir, _) = rope(12);
    let b = made(
        &ir,
        "\"seconds\": 1.3, \"end\": \"base\", \"chain\": [{\"from\": \"rope0\", \"to\": \"rope11\", \
         \"stiffness\": 0.05, \"gravity\": 1, \"pins\": [{\"bone\": \"rope0\"}, {\"bone\": \"rope8\", \
         \"to\": \"L Hand\", \"from\": 0.31, \"till\": 0.9}]}], \"reach\": [{\"bone\": \"L Hand\", \
         \"at\": [2, -11, 3], \"through\": [[5, -8, 4]], \"from\": 0.5, \"till\": 0.8, \"roll\": 15}, \
         {\"bone\": \"R Hand\", \"to\": \"gun\"}], \"hand\": [{\"t\": 0.4, \
         \"bone\": \"L Hand\", \"shape\": \"fist\"}], \"keys\": [{\"t\": 0.6, \"bone\": \"gun\", \
         \"turn\": {\"axis\": [1, 2, 0], \"deg\": 21}}]",
    );
    let all = b.frames.iter().flatten();
    let bytes = all.flat_map(|p| p.position.into_iter().chain(p.quat));
    let bytes = bytes.flat_map(f32::to_le_bytes);
    // FNV-1a.
    let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    assert_eq!((b.frames.len(), hash), (40, 10_385_634_543_771_095_878));
}
