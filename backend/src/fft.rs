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
        let hanning_val = (idx as f64 * PI / window_size).sin().powf(2.0);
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

use ndarray::Array1;
use ndarray::prelude::*;
pub fn create_chroma_filter(
    n_chroma: usize,
    n_fft: usize,
    sr: usize,
    _base_c: bool,
) -> Array2<f64> {
    // TODO enable changing the base note for octave (as in make base_c do something)
    // frequencies = fft bin center frequencies
    let mut freqs: Array1<f64> = Array1::linspace(0.0, sr as f64 / 2.0, 1 + n_fft / 2);

    let mut frqbins = hz_to_octs(&mut freqs, 0.0, n_chroma).mapv(|x| x * n_chroma as f64);

    // prepend "fake" 0-Hz bin
    let first = frqbins[0] - 1.5 * n_chroma as f64;
    frqbins = ndarray::concatenate(Axis(0), &[array![first].view(), frqbins.view()]).unwrap();

    // binwidthbins
    let mut binwidthbins = &frqbins.slice(s![1..]) - &frqbins.slice(s![..-1]);
    binwidthbins.mapv_inplace(|x| if x.is_finite() && x > 1.0 { x } else { 1.0 });

    binwidthbins =
        ndarray::concatenate(Axis(0), &[binwidthbins.view(), array![1.0].view()]).unwrap();

    // D = subtract.outer(frqbins, arange(n_chroma)).T
    let chroma_range = Array1::from_iter((0..n_chroma).map(|x| x as f64));

    let mut d = Array2::<f64>::zeros((n_chroma, frqbins.len()));
    for (i, c) in chroma_range.iter().enumerate() {
        d.row_mut(i).assign(&(&frqbins - *c));
    }

    let n_chroma2 = (n_chroma as f64 / 2.0).round();

    // D = remainder(D + n_chroma2 + 10*n_chroma, n_chroma) - n_chroma2
    d.mapv_inplace(|x| ((x + n_chroma2 + 10.0 * n_chroma as f64) % n_chroma as f64) - n_chroma2);

    // Gaussian bumps
    let mut wts = Array2::<f64>::zeros(d.raw_dim());

    for i in 0..n_chroma {
        let row = d.row(i);
        let bw = binwidthbins[i].max(1e-12); // never zero
        wts.row_mut(i)
            .assign(&row.mapv(|x| (-0.5 * (2.0 * x / bw).powi(2)).exp()));
    }

    // normalize columns (axis=0)
    for mut col in wts.axis_iter_mut(Axis(1)) {
        let norm = col.mapv(|x| x.abs()).sum();
        if norm.is_finite() && norm > 0.0 {
            col.mapv_inplace(|x| x / norm);
        } else {
            // fallback: avoid NaN
            col.fill(0.0);
        }
    }

    // remove aliasing columns (equivalent to [:, :1 + n_fft//2])
    wts.slice(s![.., ..1 + n_fft / 2]).to_owned()
}
