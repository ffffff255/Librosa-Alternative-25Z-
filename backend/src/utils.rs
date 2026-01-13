use ndarray::Array1;
use num::{Float, NumCast, traits::Euclid};
use rayon::iter::{IntoParallelIterator, ParallelIterator};

/// Creates a mapping from frequency to octave
/// # Arguments
///
/// + `freqs` - Frequencies to create the mapping for
/// + `tuning` - Tuning deviation from A440 in fractions of a chroma bin.
/// + `bins_per_octave` - Number of chroma bins
pub fn hz_to_octs<F>(freqs: &ndarray::Array1<F>, tuning: F, bins_per_octave: usize) -> Array1<F>
where
    F: Float + Euclid + Sync + Send,
{
    let bins_f = NumCast::from(bins_per_octave).unwrap();
    // Calculate the base frequency (C0 is roughly 16.35Hz, but we follow Librosa's tuning logic)
    let a440: F = F::from(440.0).unwrap() * F::from(2.0).unwrap().powf(tuning / bins_f);
    let base_freq = a440 / F::from(16.0).unwrap();

    // Use a small epsilon to avoid log2(0.0)
    let fmin = F::from(1e-10).unwrap();

    // Parallelize the mapping using Rayon
    let data: Vec<F> = freqs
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

pub fn rfft_freq<F>(n_fft: usize, sr: F) -> Array1<F>
where
    F: Float,
{
    if n_fft & 1 == 0 {
        Array1::<F>::linspace(F::zero(), sr / F::from(2.0).unwrap(), 1 + n_fft / 2)
    } else {
        Array1::<F>::linspace(
            F::zero(),
            sr * F::from(n_fft - 1).unwrap() / F::from(n_fft).unwrap() / F::from(2.0).unwrap(),
            1 + n_fft / 2,
        )
    }
}

pub fn mel_freq<F>(n_mel: usize, f_max: F) -> Array1<F>
where
    F: Float,
{
    let min_mel = hz_to_mel(F::zero());
    let max_mel = hz_to_mel(f_max);
    mel_to_hz_array(&mut Array1::<F>::linspace(min_mel, max_mel, n_mel))
}

pub fn hz_to_mel<F>(freq: F) -> F
where
    F: Float,
{
    F::from(2595.0).unwrap() * (F::one() + freq / F::from(700.0).unwrap()).log10()
}

pub fn hz_to_mel_array(freqs: &mut ndarray::Array1<f64>) -> Array1<f64> {
    freqs.map(|freq| hz_to_mel(*freq))
}

pub fn mel_to_hz<F>(mel: F) -> F
where
    F: Float,
{
    F::from(700.0).unwrap()
        * (F::from(10.0).unwrap().powf(mel / F::from(2595.0).unwrap()) - F::one())
}

pub fn mel_to_hz_array<F>(mels: &mut ndarray::Array1<F>) -> Array1<F>
where
    F: Float,
{
    mels.map(|mel| mel_to_hz(*mel))
}
