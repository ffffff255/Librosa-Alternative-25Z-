use backend::{
    fft::create_spectrogram,
    io::{SamplesInfo, load_file},
};
use ndarray::Axis;
use rustfft::num_complex::Complex;

#[test]
fn test_fft_result() {
    let mut samples_info = SamplesInfo {
        samples: vec![
            Complex {
                re: 10.0f64,
                im: 0.0f64
            };
            16
        ],
        sample_rate: 44100,
    };
    create_spectrogram(&mut samples_info, 1024, 512);
}

fn test_fft_with_single_tone_file(
    filename: &str,
    window_size: usize,
    hopsize: usize,
    expected_frequency: f64,
) {
    let mut samples_info = load_file(filename).unwrap();
    let result = create_spectrogram(&mut samples_info, window_size, hopsize);
    println!("{:?}", result.shape());
    // Ignore the last one since it isnt exactly a valid fragment
    result
        .axis_iter(ndarray::Axis(0))
        .take(result.len_of(Axis(0)) - 1)
        .for_each(|frame| {
            // Using only half of the values, since the values are almost mirrored
            let (idx, _) = frame
                .into_iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
                .unwrap();
            let min_freq_eps: f64 = samples_info.sample_rate as f64 / window_size as f64;
            let freq = idx as f64 * min_freq_eps;
            println!("Freq: {}, eps: {}", freq, min_freq_eps);
            assert!((freq - expected_frequency).abs() < min_freq_eps);
        });
}

#[test]
fn test_fft_with_file_440() {
    // The file is a 440hz tone, so the most energy should be around there
    let window_size = 16384;
    let hopsize = window_size / 2;
    test_fft_with_single_tone_file("../testfiles/440hz.wav", window_size, hopsize, 440.0);
}
#[test]
fn test_fft_with_file_520() {
    // The file is a 440hz tone, so the most energy should be around there
    let window_size = 16384;
    let hopsize = window_size / 2;
    test_fft_with_single_tone_file("../testfiles/520hz.wav", window_size, hopsize, 520.0);
}
#[test]
fn test_fft_with_file_260() {
    // The file is a 440hz tone, so the most energy should be around there
    let window_size = 16384;
    let hopsize = window_size / 2;
    test_fft_with_single_tone_file("../testfiles/260hz.wav", window_size, hopsize, 260.0);
}
#[test]
fn test_fft_with_file_20000() {
    // The file is a 440hz tone, so the most energy should be around there
    let window_size = 16384;
    let hopsize = window_size / 2;
    test_fft_with_single_tone_file("../testfiles/20000hz.wav", window_size, hopsize, 20000.0);
}
