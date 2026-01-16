use librosa_alternative_backend::utils::hz_to_octs;
use rustfft::num_traits::abs;

#[test]
// Very basic sanity test for this helper function
fn test_hz_to_octave_440() {
    let result = hz_to_octs(&mut ndarray::Array1::from_vec(vec![440.0]), 0.0, 12);
    assert!(abs(result[0] - 4.0) <= 0.001);
}
#[test]
fn test_hz_to_octave_others() {
    let result = hz_to_octs(
        &mut ndarray::Array1::from_vec(vec![32.0, 64.0, 128.0, 256.0]),
        0.0,
        12,
    );
    result
        .iter()
        .zip(vec![0.219, 1.219, 2.219, 3.219])
        .for_each(|(r, v)| {
            assert!(abs(r - v) <= 0.001);
        });
}
#[test]
fn test_hz_to_octave_0() {
    let result = hz_to_octs(&mut ndarray::Array1::from_vec(vec![0.0]), 0.0, 12);
    // Does not return a valid octave
    assert!(result[0] <= 0.0);
}
