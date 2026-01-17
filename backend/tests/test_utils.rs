use approx::assert_relative_eq;
use librosa_alternative_backend::utils::hz_to_octs;
use librosa_alternative_backend::utils::{
    hz_to_mel, hz_to_mel_array, mel_freq, mel_to_hz, mel_to_hz_array, rfft_freq,
};
use ndarray::Array1;
use rustfft::num_traits::abs;

#[test]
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

#[test]
fn test_hz_to_mel() {
    // Known value: 0 Hz should be 0 Mel
    assert_relative_eq!(hz_to_mel(0.0), 0.0);

    // Known value: 1000 Hz is approx 1000 Mel (1000.0/700.0 + 1.0 log10 * 2595)
    // ≈ 999.985
    assert_relative_eq!(hz_to_mel(1000.0), 999.985, epsilon = 1e-3);

    // High frequency test
    let mel_high = hz_to_mel(10_000.0);
    assert!(mel_high > 0.0);
}

#[test]
fn test_mel_to_hz() {
    // Inverse of 0 should be 0
    assert_relative_eq!(mel_to_hz(0.0), 0.0);

    // Test round-trip consistency
    let original_hz = 440.0;
    let mel = hz_to_mel(original_hz);
    let back_to_hz = mel_to_hz(mel);
    assert_relative_eq!(
        original_hz,
        back_to_hz,
        epsilon = 1e-10,
        max_relative = 0.0001
    );
}

#[test]
fn test_mel_hz_array_conversions() {
    let freqs = Array1::from_vec(vec![0.0, 1000.0, 5000.0]);
    let mels = hz_to_mel_array(&mut freqs.clone());

    // Check individual conversions within array
    assert_relative_eq!(mels[0], hz_to_mel(0.0), max_relative = 0.0001);
    assert_relative_eq!(mels[1], hz_to_mel(1000.0), max_relative = 0.0001);

    // Test reverse array conversion
    let mut mels_mut = mels.clone();
    let back_freqs = mel_to_hz_array(&mut mels_mut);

    // Check array equality after round trip
    assert_eq!(back_freqs.len(), 3);
    assert_relative_eq!(back_freqs[2], 5000.0, epsilon = 1e-10);
}

#[test]
fn test_rfft_freq_even() {
    let n_fft = 512;
    let sr = 16000.0;
    let freqs = rfft_freq(n_fft, sr);

    // Size check: (n_fft / 2) + 1
    assert_eq!(freqs.len(), 257);

    // First bin is DC (0 Hz)
    assert_relative_eq!(freqs[0], 0.0, max_relative = 0.0001);

    // Last bin is Nyquist (sr / 2)
    assert_relative_eq!(freqs[freqs.len() - 1], 8000.0, max_relative = 0.0001);

    // Step size check (sr / n_fft)
    let step = 16000.0 / 512.0;
    assert_relative_eq!(freqs[1] - freqs[0], step, max_relative = 0.0001);
    assert_relative_eq!(
        freqs[10] - freqs[9],
        step,
        epsilon = 1e-10,
        max_relative = 0.0001
    );
}

#[test]
fn test_rfft_freq_odd() {
    // While standard FFTs are usually powers of 2 (even),
    // the function handles odd logic differently.
    let n_fft = 5;
    let sr = 100.0;
    // Calculation:
    // n_fft_f = 5.0
    // end point = sr * 5.0 - 1.0 / 5.0 / 2.0 -> This looks like specific logic in your function
    // linspace count = 1 + 2 = 3 points.

    let freqs = rfft_freq(n_fft, sr);
    assert_eq!(freqs.len(), 3);
    assert_relative_eq!(freqs[0], 0.0, max_relative = 0.0001);
}

#[test]
fn test_mel_freq_generation() {
    let n_mel = 10;
    let f_max = 8000.0;
    let mel_bins = mel_freq(n_mel, f_max);

    assert_eq!(mel_bins.len(), n_mel);

    // Should start at 0 Hz (since hz_to_mel(0.0) is min)
    assert_relative_eq!(mel_bins[0], 0.0, max_relative = 0.0001);

    // Should end at f_max
    assert_relative_eq!(mel_bins[n_mel - 1], f_max, max_relative = 0.0001);

    // Verify Logarithmic Spacing:
    // The delta in Hz should increase as frequency increases.
    let low_freq_delta = mel_bins[1] - mel_bins[0];
    let high_freq_delta = mel_bins[n_mel - 1] - mel_bins[n_mel - 2];

    assert!(
        high_freq_delta > low_freq_delta,
        "Mel scale bins should widen in Hz at higher frequencies"
    );
}
