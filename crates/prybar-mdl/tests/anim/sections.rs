use super::fixture::{self, put, ANIM, DATA};

/// Both sections name the same stream, so its second reading starts over.
#[test]
fn sections_may_share_their_data() {
    let mut mdl = fixture::build(false);
    let data = (DATA - ANIM) as i32;
    #[rustfmt::skip]
    fixture::ints(&mut mdl, &[
        (ANIM + 16, 5), (ANIM + 80, 2000 - ANIM as i32), (ANIM + 84, 2),
        (2004, data), (2012, data), (2028, data),
    ]);
    // One run per frame instead of a single one.
    put(&mut mdl, DATA + 16, &[1, 1, 10, 0, 1, 1, 20, 0]);
    let ir = prybar_mdl::parse(&mdl).unwrap();
    assert_eq!(super::xs(&ir), [11.0, 21.0, 11.0, 21.0, 11.0]);
}
