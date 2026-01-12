use ndarray::Array1;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

/// Creates a mapping from frequency to octave
/// # Arguments
///
/// + `freqs` - Frequencies to create the mapping for
/// + `tuning` - Tuning deviation from A440 in fractions of a chroma bin.
/// + `bins_per_octave` - Number of chroma bins
pub fn hz_to_octs(
    freqs: &ndarray::Array1<f64>,
    tuning: f64,
    bins_per_octave: usize,
) -> Array1<f64> {
    let bins_f = bins_per_octave as f64;
    // Calculate the base frequency (C0 is roughly 16.35Hz, but we follow Librosa's tuning logic)
    let a440 = 440.0 * 2.0f64.powf(tuning / bins_f);
    let base_freq = a440 / 16.0;

    // Use a small epsilon to avoid log2(0.0)
    let fmin = 1e-10;

    // Parallelize the mapping using Rayon
    let data: Vec<f64> = freqs
        .as_slice()
        .unwrap()
        .into_par_iter()
        .map(|&freq| {
            let f_clamped = if freq < fmin { fmin } else { freq };
            (f_clamped / base_freq).log2()
        })
        .collect();

    Array1::from_vec(data)
}

pub fn rfft_freq(
    n_fft: usize,
    sr: usize,
) -> Array1<f64> {
    if n_fft&1 == 0 {Array1::<f64>::linspace(0.0, sr as f64/2.0, 1+n_fft/2)}
    else {Array1::<f64>::linspace(0.0, sr as f64 * (n_fft-1) as f64 / n_fft as f64 / 2.0, 1+n_fft/2)}
}

pub fn mel_freq(
    n_mel: usize,
    f_max: f64,
) -> Array1<f64> {
    let min_mel: f64 = hz_to_mel(0.0);
    let max_mel: f64 = hz_to_mel(f_max);
    mel_to_hz_array(&mut Array1::<f64>::linspace(min_mel, max_mel, n_mel))
}

pub fn hz_to_mel(
    freq: f64,
) -> f64 {
    2595.0 * (1.0+freq/700.0).log10()
}

pub fn hz_to_mel_array(
    freqs: &mut ndarray::Array1<f64>,
) -> Array1<f64> {
    freqs.map(|freq| hz_to_mel(*freq))
}

pub fn mel_to_hz(
    mel: f64,
) -> f64 {
    700.0 * (10.0_f64.powf(mel/2595.0)-1.0)
}

pub fn mel_to_hz_array(
    mels: &mut ndarray::Array1<f64>,
) -> Array1<f64> {
    mels.map(|mel| mel_to_hz(*mel))
}