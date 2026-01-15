use crate::Real;
use ndarray::Array1;
use rayon::iter::{IntoParallelIterator, ParallelIterator};

const MEL_FREQUENCY_SCALE_FACTOR: Real = 2595.0;
const MEL_FREQUENCY_REF_POINT: Real = 700.0;
const C4_FREQUENCY: Real = 440.0;

/// Creates a mapping from frequency to octave
/// # Arguments
///
/// + `freqs` - Frequencies to create the mapping for
/// + `tuning` - Tuning deviation from A440 in fractions of a chroma bin.
/// + `bins_per_octave` - Number of chroma bins
pub fn hz_to_octs(
    freqs: &ndarray::Array1<Real>,
    tuning: Real,
    bins_per_octave: usize,
) -> Array1<Real> {
    let bins_f = bins_per_octave as Real;
    // Calculate the base frequency (C0 is roughly 16.35Hz, but we follow Librosa's tuning logic)
    let a440 = C4_FREQUENCY * (2.0 as Real).powf(tuning / bins_f);
    let base_freq = a440 / 16.0;

    // Use a small epsilon to avoid log2(0.0)
    let fmin = 1e-10;

    // Parallelize the mapping using Rayon
    let data: Vec<Real> = freqs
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

pub fn rfft_freq(n_fft: usize, sr: Real) -> Array1<Real> {
    let n_fft_f = n_fft as Real;
    if n_fft & 1 == 0 {
        Array1::<Real>::linspace(0.0, sr / 2.0, 1 + n_fft / 2)
    } else {
        Array1::<Real>::linspace(0.0, sr * n_fft_f - 1.0 / n_fft_f / 2.0, 1 + n_fft / 2)
    }
}

pub fn mel_freq(n_mel: usize, f_max: Real) -> Array1<Real> {
    let min_mel = hz_to_mel(0.0);
    let max_mel = hz_to_mel(f_max);
    mel_to_hz_array(&mut Array1::<Real>::linspace(min_mel, max_mel, n_mel))
}

pub fn hz_to_mel(freq: Real) -> Real {
    MEL_FREQUENCY_SCALE_FACTOR * (1.0 + freq / MEL_FREQUENCY_REF_POINT).log10()
}

pub fn hz_to_mel_array(freqs: &mut ndarray::Array1<f64>) -> Array1<f64> {
    freqs.map(|freq| hz_to_mel(*freq))
}

pub fn mel_to_hz(mel: Real) -> Real {
    MEL_FREQUENCY_REF_POINT * ((10.0 as Real).powf(mel / MEL_FREQUENCY_SCALE_FACTOR) - 1.0)
}

pub fn mel_to_hz_array(mels: &mut ndarray::Array1<Real>) -> Array1<Real> {
    mels.map(|mel| mel_to_hz(*mel))
}
