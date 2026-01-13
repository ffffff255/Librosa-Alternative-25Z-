use backend::io::SamplesInfo;
use backend::{
    fft::{Filter, MelFilter, create_spectrogram},
    io::load_file,
    utils::mel_freq,
};
use ndarray::Array2;
use ndarray::{Axis, s};
use rustfft::num_complex::Complex;
use std::f64;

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

#[test]
fn mel_handles_small_fft() {
    let n_mel = 8usize;
    let n_fft = 4usize; // very small FFT
    // create a tiny SamplesInfo: sample rate 8000, few samples
    let samples: Vec<Complex<f64>> = vec![Complex { re: 1.0, im: 0.0 }; 16];
    let mut si = SamplesInfo {
        samples,
        sample_rate: 8000,
    };
    let hop = n_fft / 2;
    let spectra = create_spectrogram(&mut si, n_fft, hop)
        .slice(s![.., 0..=n_fft / 2])
        .to_owned()
        .reversed_axes();

    let mut spec = spectra.clone();
    let mf = MelFilter::new(si.sample_rate as usize, n_fft, n_mel);
    let mel = mf.apply_filter_in_place(&mut spec);
    assert_eq!(mel.nrows(), n_mel);
}

#[test]
fn mel_n_mel_zero_returns_empty() {
    let n_mel = 0usize;
    let n_fft = 64usize;
    let samples: Vec<Complex<f64>> = vec![Complex { re: 0.5, im: 0.0 }; 512];
    let mut si = SamplesInfo {
        samples,
        sample_rate: 44100,
    };
    let hop = n_fft / 2;
    let spectra = create_spectrogram(&mut si, n_fft, hop)
        .slice(s![.., 0..=n_fft / 2])
        .to_owned()
        .reversed_axes();

    let mf = MelFilter::new(si.sample_rate as usize, n_fft, n_mel);
    let fb: Array2<f64> = mf.create_filter();
    assert_eq!(fb.nrows(), 0);

    let mut spec = spectra.clone();
    let mel = mf.apply_filter_in_place(&mut spec);
    assert_eq!(mel.nrows(), 0);
}

#[test]
fn mel_handles_more_mels_than_freqs() {
    let n_fft = 8usize; // pos freqs = 1 + 8/2 = 5
    let n_mel = 10usize; // more mel bands than freqs
    let samples: Vec<Complex<f64>> = vec![Complex { re: 0.1, im: 0.0 }; 512];
    let si = SamplesInfo {
        samples,
        sample_rate: 8000,
    };
    let mf = MelFilter::new(si.sample_rate as usize, n_fft, n_mel);
    let fb: Array2<f64> = mf.create_filter();
    assert_eq!(fb.nrows(), n_mel);
    // ensure values are finite
    assert!(fb.iter().all(|v| v.is_finite()));
}

#[test]
fn mel_handles_dc_input_and_nan() {
    // DC-dominated input (constant samples) and NaN propagation test
    let n_mel = 24usize;
    let n_fft = 1024usize;
    let samples: Vec<Complex<f64>> = vec![Complex { re: 1.0, im: 0.0 }; n_fft * 2];
    let mut si = SamplesInfo {
        samples,
        sample_rate: 44100,
    };
    let hop = n_fft / 2;
    let spectra = create_spectrogram(&mut si, n_fft, hop)
        .slice(s![.., 0..=n_fft / 2])
        .to_owned()
        .reversed_axes();

    // Ensure DC input produces some non-zero mel energy and finite values
    let mut spec_clone = spectra.clone();
    let mf = MelFilter::new(si.sample_rate as usize, n_fft, n_mel);
    let mel = mf.apply_filter_in_place(&mut spec_clone);
    let mel_mean = mel.mean_axis(Axis(1)).unwrap();
    assert!(mel_mean.iter().any(|v| v.is_finite()));
    assert!(mel_mean.iter().any(|v| *v > 0.0));

    // Inject a NaN into the spectrogram and ensure filter doesn't panic and produces non-finite outputs
    let mut spectra_with_nan: Array2<f64> = spectra.mapv(|x| x as f64);
    spectra_with_nan[[0, 0]] = f64::NAN;
    // convert to mutable generic type for the filter
    let mut spectra_generic = spectra_with_nan.mapv_into(|x| x);
    let mel_nan = mf.apply_filter_in_place(&mut spectra_generic);
    assert!(mel_nan.iter().any(|v| !v.is_finite()));
}
