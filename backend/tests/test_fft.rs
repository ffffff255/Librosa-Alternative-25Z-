use backend::{
    fft::{ChromaFilter, Filter, create_spectrogram},
    io::{SamplesInfo, load_file},
};
use ndarray::{Axis, s};
use rustfft::num_complex::Complex;

// Note bins in base C
const C_NOTE: usize = 0;
const A_NOTE: usize = 9;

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
    // Ignore the last one since it isnt exactly a valid fragment
    result
        .axis_iter(ndarray::Axis(0))
        .take(result.len_of(Axis(0)) - 1)
        .for_each(|frame| {
            // Using only half of the values, since the values are almost mirrored
            let (idx, _) = frame
                .slice(s![0..hopsize])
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
fn chroma_detects_a440() {
    let max_bin = max_bin_of_wave("../testfiles/440hz.wav", false);
    // 1 is the bin the A4 Note will get to with this resolution
    assert_eq!(max_bin, 0);
}
#[test]
fn chroma_detects_a440_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/440hz.wav", true);
    // With sufficient frequency resolution it does work correctly and returns an A_NOTE, however, its kinda pointless to go that high
    assert_eq!(max_bin, A_NOTE);
}
#[test]
fn chroma_detects_a520_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/520hz.wav", true);
    assert_eq!(max_bin, C_NOTE);
}
#[test]
fn chroma_detects_a260_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/260hz.wav", true);
    assert_eq!(max_bin, C_NOTE);
}

/// Utility function do make a non-full chromagram and get it's max bin
/// It only makes sense for single frequency files since that note should be dominant
fn max_bin_of_wave(filename: &str, base_c: bool) -> usize {
    use ndarray::Axis;
    let mut samples_info = load_file(filename).unwrap();
    let n_chroma = 12;
    let n_fft = 4096;
    let hop_size = n_fft / 2;
    let spectra = create_spectrogram(&mut samples_info, n_fft, hop_size)
        .slice(s![.., 0..=n_fft / 2])
        .to_owned()
        .reversed_axes();
    let cf = ChromaFilter::<f64>::new(samples_info.sample_rate as usize, n_fft, n_chroma, base_c);
    spectra.mapv(|x| x * x);
    // Chroma filter
    let wts = cf.create_filter();

    // Apply chroma: (chroma, freq) @ (freq, time)
    let chroma = wts.dot(&spectra);

    // Average over time
    let chroma_mean = chroma.mean_axis(Axis(1)).unwrap();

    // Find peak
    let (max_bin, _) = chroma_mean
        .indexed_iter()
        .filter(|(_, v)| v.is_finite()) // skip NaNs
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .expect("No valid values in chroma_mean");
    max_bin
}
