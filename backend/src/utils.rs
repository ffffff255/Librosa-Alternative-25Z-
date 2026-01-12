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
