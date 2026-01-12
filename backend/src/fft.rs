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

pub fn create_chromagram_from_fft(
    s: &mut Array2<f64>,
    n_chroma: usize,
    n_fft: usize,
    sr: usize,
    base_c: bool,
) -> Array2<f64> {
    let chroma_fb = create_chroma_filter(n_chroma, n_fft, sr, base_c);
    // Apply chroma: (chroma, freq) @ (freq, time)
    chroma_fb.dot(s)
}

use ndarray::Array1;
use ndarray::prelude::*;

fn create_binwidthbins(frqbins: &Array1<f64>) -> Array1<f64> {
    // binwidthbins
    let mut binwidthbins = &frqbins.slice(s![1..]) - &frqbins.slice(s![..-1]);
    binwidthbins.mapv_inplace(|x| if x.is_finite() && x > 1.0 { x } else { 1.0 });

    ndarray::concatenate(Axis(0), &[binwidthbins.view(), array![1.0].view()]).unwrap()
}

pub fn create_chroma_filter(n_chroma: usize, n_fft: usize, sr: usize, base_c: bool) -> Array2<f64> {
    // TODO enable changing the base note for octave (as in make base_c do something)
    // frequencies = fft bin center frequencies
    let mut freqs: Array1<f64> = Array1::linspace(0.0, sr as f64 / 2.0, 1 + n_fft / 2);

    let mut frqbins = hz_to_octs(&mut freqs, 0.0, n_chroma).mapv(|x| x * n_chroma as f64);

    // For now we don't prepend the fake bin, it seems to work better this way
    // // prepend "fake" 0-Hz bin
    let first = frqbins[0] - 1.5 * n_chroma as f64;
    frqbins = ndarray::concatenate(Axis(0), &[array![first].view(), frqbins.view()]).unwrap();

    let binwidthbins = create_binwidthbins(&frqbins);

    // D = subtract.outer(frqbins, arange(n_chroma)).T
    let chroma_range = Array1::from_iter((0..n_chroma).map(|x| x as f64));

    let mut d = Array2::<f64>::zeros((n_chroma, frqbins.len()));
    for (i, c) in chroma_range.iter().enumerate() {
        d.row_mut(i).assign(&(&frqbins - *c));
    }

    let n_chroma2 = (n_chroma as f64 / 2.0).round();
    d.mapv_inplace(|x| {
        ((x + n_chroma2 + 10.0 * n_chroma as f64).rem_euclid(n_chroma as f64)) - n_chroma2
    });

    // Gaussian bumps
    let mut wts = Array2::<f64>::zeros(d.raw_dim());

    for i in 0..n_chroma {
        let row = d.row(i);
        let bw = binwidthbins[i].max(1e-12); // never zero
        wts.row_mut(i)
            .assign(&row.mapv(|x| (-0.5 * (2.0 * x / bw).powi(2)).exp()));
    }
    let ctroct = hz_to_octs(&mut array![440.0], 0.0, n_chroma)[0];
    let octwidth = 4.0; // librosa default

    for (j, frq) in frqbins.iter().enumerate() {
        let oct = frq / n_chroma as f64;
        let w = (-0.5 * ((oct - ctroct) / octwidth).powi(2)).exp();
        wts.column_mut(j).mapv_inplace(|x| x * w);
    }
    // remove aliasing columns (equivalent to [:, :1 + n_fft//2])
    wts = wts.slice(s![.., ..1 + n_fft / 2]).to_owned();

    // normalize columns (axis=0)
    for mut col in wts.axis_iter_mut(Axis(1)) {
        let norm = col.fold(0.0, |a: f64, &b| a.max(b));
        if norm.is_finite() && norm > 0.0 {
            col.mapv_inplace(|x| x / norm);
        } else {
            // fallback: avoid NaN
            col.fill(0.0);
        }
    }
    if base_c {
        // rotate rows so row 0 = C, like librosa's base_c=True
        let shift = 3 * (n_chroma as isize / 12); // 3 for default 12-chroma, no minus because it's inverted in the roll_rows func
        roll_rows_inplace(&mut wts, shift);
    }
    wts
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
