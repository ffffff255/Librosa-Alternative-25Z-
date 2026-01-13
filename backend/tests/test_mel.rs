use backend::{
    fft::{Filter, MelFilter, create_spectrogram},
    io::load_file,
    utils::mel_freq,
};
use ndarray::{Axis, s};

fn max_mel_bin_of_wave(filename: &str, n_mel: usize, n_fft: usize) -> usize {
    let mut samples_info = load_file(filename).unwrap();
    let hop_size = n_fft / 2;
    let mut spectra = create_spectrogram(&mut samples_info, n_fft, hop_size)
        .slice(s![.., 0..=n_fft / 2])
        .to_owned()
        .reversed_axes();

    let mf = MelFilter::new(samples_info.sample_rate as usize, n_fft, n_mel);
    let mel_spec = mf.apply_filter_in_place(&mut spectra);

    let mel_mean = mel_spec.mean_axis(Axis(1)).unwrap();
    let (max_bin, _) = mel_mean
        .indexed_iter()
        .filter(|(_, v)| v.is_finite())
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .expect("No valid values in mel_mean");
    max_bin
}

fn expected_mel_bin(sr: usize, n_mel: usize, freq: f64) -> usize {
    let f_max = sr as f64 / 2.0;
    let mel_freqs = mel_freq(n_mel + 2, f_max);
    let centers = mel_freqs.slice(s![1..=n_mel]).to_owned();
    let mut best_idx = 0usize;
    let mut best_dist = f64::INFINITY;
    for (i, &c) in centers.iter().enumerate() {
        let d = (c - freq).abs();
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    best_idx
}

#[test]
fn mel_detects_440() {
    let n_mel = 40;
    let n_fft = 16384;
    let max_bin = max_mel_bin_of_wave("../testfiles/440hz.wav", n_mel, n_fft);
    let expected = expected_mel_bin(44100, n_mel, 440.0);
    assert_eq!(max_bin, expected);
}

#[test]
fn mel_detects_520() {
    let n_mel = 40;
    let n_fft = 16384;
    let max_bin = max_mel_bin_of_wave("../testfiles/520hz.wav", n_mel, n_fft);
    let expected = expected_mel_bin(44100, n_mel, 520.0);
    assert_eq!(max_bin, expected);
}

#[test]
fn mel_detects_260() {
    let n_mel = 40;
    let n_fft = 16384;
    let max_bin = max_mel_bin_of_wave("../testfiles/260hz.wav", n_mel, n_fft);
    let expected = expected_mel_bin(44100, n_mel, 260.0);
    assert_eq!(max_bin, expected);
}
