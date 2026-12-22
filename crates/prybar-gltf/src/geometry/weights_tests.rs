use super::weights::one;

#[test]
fn weights_are_cleaned_and_normalized() {
    let (j, w) = one(
        &[(1, 0.5), (1, 0.25), (9, 0.5), (2, f32::NAN), (0, 0.25)],
        3,
    );
    assert_eq!(j, [1, 0, 0, 0]);
    assert_eq!(w[0] + w[1], 1.0);
    assert_eq!(one(&[], 3), ([0; 4], [1.0, 0.0, 0.0, 0.0]));
    assert_eq!(one(&[(5, 1.0)], 3).1, [1.0, 0.0, 0.0, 0.0]);
}
