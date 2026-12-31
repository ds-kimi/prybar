use super::model::made;

/// Every kind of block at once. The same numbers must come out on every
/// system, so they are stored here and not compared with a second run.
#[test]
fn the_same_everywhere() {
    let b = made(
        "\"base\": {\"sequence\": \"work\", \"speed\": 0.7}, \"end\": \"base\", \"keys\": [\
         {\"t\": 0.21, \"bone\": \"gun\", \"ease\": \"snap\", \"turn\": [{\"axis\": [1, 2, 3], \"deg\": 33}, \
         {\"axis\": \"-y\", \"deg\": 71}], \"move\": [1, 0.3, 0]}, \
         {\"t\": 0.4, \"bone\": \"gun\", \"ease\": \"in\", \"turn\": {\"axis\": \"x\", \"deg\": 100}, \"in\": \"L Hand\"}], \
         \"follow\": [{\"bones\": [\"mag\"], \"to\": \"gun\", \"keep\": \"motion\"}, \
         {\"bones\": [\"mag\"], \"to\": \"L Hand\", \"from\": 0.3, \"till\": 0.55}]",
    )
    .unwrap();
    let all = b.frames.iter().flatten();
    let bytes = all.flat_map(|p| p.position.into_iter().chain(p.quat));
    let bytes = bytes.flat_map(f32::to_le_bytes);
    // FNV-1a.
    let hash = bytes.fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    assert_eq!((b.frames.len(), hash), (15, 14_229_165_891_706_126_144));
}
