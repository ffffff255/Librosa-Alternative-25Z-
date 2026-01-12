use crate::io::SamplesInfo;
use crate::utils::hz_to_octs;
use ndarray::{Array2, ArrayView1, Axis, s};
use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::PI;
type Cf64 = Complex<f64>;

/// Applies the Hann window function to the given buffer
/// # Arguments
/// + `buffer` - the buffer to apply the window function to
/// + `window_size` - the window size to use
fn apply_hann_window(buffer: &mut [Cf64], window_size: &f64) {
    buffer.par_iter_mut().enumerate().for_each(|(idx, v)| {
        let hanning_val = (idx as f64 * PI / (window_size - 1.0)).sin().powf(2.0);
        *v *= hanning_val;
    });
}

/// Calculates the magnitude for each value in a buffer, replacing the original value
/// # Arguments
/// + `buffer` - the buffer to perform the calculation for
fn convert_complex_to_magnitude(buffer: &mut [Cf64]) {
    buffer.par_iter_mut().for_each(|v| {
        let temporary = v.re.powf(2.0) + v.im.powf(2.0);
        v.re = temporary.sqrt();
        v.im = 0.0;
    });
}

/// Creates a spectrogram for a given sample buffer
/// # Arguments
///
/// + `samples_info` - Sample buffer and sample rate
/// + `window_size` - Determines the window size for fft, typically 512 or 1024
/// + `hop_size` - Determines the window size for fft, typically half or 1/4 of window size
pub fn create_spectrogram(
    samples_info: &mut SamplesInfo,
    window_size: usize,
    hop_size: usize,
) -> Array2<f64> {
    // Prepare the fft algorithm
    let mut planner: FftPlanner<f64> = FftPlanner::new();
    let fft = planner.plan_fft_forward(window_size);

    let row_amount = samples_info.samples.len() / hop_size;
    let mut spectrogram_vector = Array2::<Cf64>::zeros((row_amount, window_size));

    // FIXME I'm pretty sure we can paralelize this but i'm not sure how
    samples_info
        .samples
        .windows(window_size)
        .step_by(hop_size)
        .enumerate()
        .for_each(|(idx, f)| {
            let mut buffer = spectrogram_vector.slice_mut(s![idx, ..]);
            buffer.assign(&ArrayView1::from(&f));
            apply_hann_window(buffer.as_slice_mut().unwrap(), &(window_size as f64));
            fft.process(buffer.as_slice_mut().unwrap());
            convert_complex_to_magnitude(buffer.as_slice_mut().unwrap());
        });

    spectrogram_vector.mapv(|v| v.re)
}
/// Creates a chromagram for a given spectrogram
/// # Arguments
///
/// + `s` - the spectrogram
/// + `n_chroma` - number of chroma bins
/// + `window_size` - window size used for the spectrogram
/// + `sr` - sample rate
/// + `base_c` - flag indicating wether the scales starts at A or C
pub fn create_chromagram_from_fft(
    s: &mut Array2<f64>,
    n_chroma: usize,
    window_size: usize,
    sr: usize,
    base_c: bool,
) -> Array2<f64> {
    let chroma_fb = create_chroma_filter(n_chroma, window_size, sr, base_c);
    // We clone here to not break the spectrogram on the client side
    let s_clone = s.clone().mapv_into(|x| x * x);

    // Apply chroma: (chroma, freq) @ (freq, time)
    chroma_fb.dot(&s_clone)
}

use ndarray::Array1;
use ndarray::prelude::*;

/// Creates the filterbank for a spectrogram with given parameters
/// # Arguments
///
/// + `n_chroma` - number of chroma bins
/// + `window_size` - window size used for the spectrogram
/// + `sr` - sample rate
/// + `base_c` - flag indicating wether the scales starts at A or C
pub fn create_chroma_filter(
    n_chroma: usize,
    window_size: usize,
    sr: usize,
    base_c: bool,
) -> Array2<f64> {
    // TODO clean this up a bit
    let n_freqs = 1 + window_size / 2;
    let freqs = Array1::linspace(0.0, sr as f64 / 2.0, n_freqs);

    //  Map frequencies to octaves, but handle the 0Hz (DC) case
    let frqbins = hz_to_octs(&freqs, 0.0, n_chroma).mapv(|x| x * n_chroma as f64);

    // Calculate distances in octave space
    let d = calculate_octave_space_distance(n_chroma, n_freqs, &frqbins);

    // Apply Gaussian weights
    // We use a fixed sigma (0.1 in octave space is common) instead of variable bin widths
    // to keep the filter response consistent across the spectrum.
    let sigma = 0.1 * n_chroma as f64;
    let mut wts = d.mapv(|x| (-0.5 * (1.1 * x / sigma).powi(2)).exp());

    apply_octave_weighing(n_chroma, frqbins, n_chroma as f64, &mut wts);

    apply_l2_normalization(&mut wts);

    if base_c {
        // Shift from A (default) to C
        let shift = 3 * (n_chroma as isize / 12);
        roll_rows_inplace(&mut wts, shift);
    }

    wts
}

fn calculate_octave_space_distance(
    n_chroma: usize,
    n_freqs: usize,
    frqbins: &ArrayBase<ndarray::OwnedRepr<f64>, Dim<[usize; 1]>, f64>,
) -> ArrayBase<ndarray::OwnedRepr<f64>, Dim<[usize; 2]>, f64> {
    let chroma_range = Array1::from_iter((0..n_chroma).map(|x| x as f64));
    let mut d = Array2::<f64>::zeros((n_chroma, n_freqs));

    let n_chroma_f = n_chroma as f64;
    let n_chroma2 = n_chroma_f / 2.0;

    for i in 0..n_chroma {
        let target_bin = chroma_range[i];
        d.row_mut(i).assign(&frqbins.mapv(|f| {
            // Circular distance calculation
            (f - target_bin + n_chroma2).rem_euclid(n_chroma_f) - n_chroma2
        }));
    }
    d
}

fn apply_l2_normalization(wts: &mut ArrayBase<ndarray::OwnedRepr<f64>, Dim<[usize; 2]>, f64>) {
    // L2 Normalization
    // This prevents the edge bins from being artificially boosted.
    for mut row in wts.axis_iter_mut(Axis(0)) {
        let l2_norm = row.fold(0.0, |acc, &x| acc + x.powi(2)).sqrt();
        if l2_norm > 1e-10 {
            row.mapv_inplace(|x| x / l2_norm);
        }
    }
}

fn apply_octave_weighing(
    n_chroma: usize,
    frqbins: ArrayBase<ndarray::OwnedRepr<f64>, Dim<[usize; 1]>, f64>,
    n_chroma_f: f64,
    wts: &mut ArrayBase<ndarray::OwnedRepr<f64>, Dim<[usize; 2]>, f64>,
) {
    // Apply Octave Weighting (Slaney-style)
    // This emphasizes the mid-range (where musical notes actually live)
    let ctroct = hz_to_octs(&mut array![440.0], 0.0, n_chroma)[0];
    let octwidth = 2.0;
    // Narrower width focuses on musical frequencies

    for (j, &f_oct) in frqbins.iter().enumerate() {
        let oct = f_oct / n_chroma_f;
        let w = (-0.5 * ((oct - ctroct) / octwidth).powi(2)).exp();
        for i in 0..n_chroma {
            wts[[i, j]] *= w;
        }
    }
}

fn roll_rows_inplace(arr: &mut Array2<f64>, shift: isize) {
    let n_rows = arr.nrows() as isize;
    if n_rows == 0 {
        return;
    }

    // normalize shift to 0..n_rows-1
    let k = ((shift % n_rows) + n_rows) % n_rows;

    if k == 0 {
        return;
    }

    // helper to reverse rows in range [start..end)
    fn reverse_rows(arr: &mut Array2<f64>, start: usize, end: usize) {
        let mut i = start;
        let mut j = end - 1;
        while i < j {
            let temp = arr.row(i).to_owned();
            let row_j = arr.row(j).to_owned();
            arr.row_mut(i).assign(&row_j);
            arr.row_mut(j).assign(&temp);
            i += 1;
            j -= 1;
        }
    }

    reverse_rows(arr, 0, k as usize);
    reverse_rows(arr, k as usize, n_rows as usize);
    reverse_rows(arr, 0, n_rows as usize);
}
