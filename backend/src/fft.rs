use crate::io::SamplesInfo;
use crate::utils::{hz_to_octs, mel_freq, rfft_freq};
use ndarray::{Array2, ArrayView1, Axis, ScalarOperand, s};
use num::traits::Euclid;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefMutIterator, ParallelIterator};
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::PI;
use std::ops::{Mul, MulAssign};
type Cf64 = Complex<f64>;
use ndarray::Array1;
use ndarray::prelude::*;
use num::{Float, NumCast};

pub trait Filter<F> {
    fn apply_filter_in_place(&self, spectra: &mut Array2<F>) -> Array2<F>;
    fn create_filter(&self) -> Array2<F>;
}
pub struct ChromaFilter<F> {
    sr: usize,
    window_size: usize,
    n_chroma: usize,
    n_chroma_f: F,
    base_c: bool,
}
impl<F> ChromaFilter<F>
where
    F: Float,
{
    /// Sets up chromagram parameters
    /// # Arguments
    ///
    /// + `sr` - sample rate
    /// + `n_chroma` - number of chroma bins
    /// + `window_size` - window size used for the spectrogram
    /// + `base_c` - flag indicating wether the scales starts at A or C
    pub fn new(sr: usize, window_size: usize, n_chroma: usize, base_c: bool) -> Self {
        Self {
            sr,
            window_size,
            n_chroma,
            // Raw unwrap since this has to be a numerical type
            n_chroma_f: F::from(n_chroma).unwrap(),
            base_c,
        }
    }
}
impl<F: 'static> Filter<F> for ChromaFilter<F>
where
    F: Float + Euclid + Send + Sync + Mul + MulAssign,
{
    /// Creates the filterbank for a spectrogram with given parameters
    /// # Arguments
    ///
    /// + `n_chroma` - number of chroma bins
    /// + `window_size` - window size used for the spectrogram
    /// + `sr` - sample rate
    /// + `base_c` - flag indicating wether the scales starts at A or C
    fn create_filter(&self) -> Array2<F> {
        // TODO clean this up a bit
        let n_freqs = 1 + self.window_size / 2;
        let freqs: Array1<F> = Array1::linspace(
            F::from(0.0).unwrap(),
            F::from(self.sr).unwrap() / F::from(2.0).unwrap(),
            n_freqs,
        );

        //  Map frequencies to octaves, but handle the 0Hz (DC) case
        let frqbins = hz_to_octs(&freqs, NumCast::from(0.0).unwrap(), self.n_chroma)
            .mapv(|x| x * NumCast::from(self.n_chroma).unwrap());

        // Calculate distances in octave space
        let d = calculate_octave_space_distance(self.n_chroma, n_freqs, &frqbins);

        // Apply Gaussian weights
        // We use a fixed sigma (0.1 in octave space is common) instead of variable bin widths
        // to keep the filter response consistent across the spectrum.
        let sigma = F::from(0.1).unwrap() * NumCast::from(self.n_chroma).unwrap();
        let mut wts = d.mapv(|x: F| {
            (F::from(-0.5).unwrap() * (F::from(1.1).unwrap() * x / sigma).powi(2)).exp()
        });

        apply_octave_weighing(self.n_chroma, frqbins, self.n_chroma_f, &mut wts);

        apply_l2_normalization(&mut wts);

        if self.base_c {
            // Shift from A (default) to C
            let shift = 3 * (self.n_chroma as isize / 12);
            roll_rows_inplace(&mut wts, shift);
        }

        wts
    }

    /// Creates a chromagram for a given spectrogram
    /// # Arguments
    ///
    /// + `s` - the spectrogram
    /// + `n_chroma` - number of chroma bins
    /// + `window_size` - window size used for the spectrogram
    /// + `sr` - sample rate
    /// + `base_c` - flag indicating wether the scales starts at A or C
    fn apply_filter_in_place(&self, spectra: &mut Array2<F>) -> Array2<F> {
        let chroma_fb = self.create_filter();

        // Apply chroma: (chroma, freq) @ (freq, time)
        chroma_fb.dot(spectra)
    }
}

pub struct MelFilter {
    sr: usize,
    window_size: usize,
    n_mel: usize,
}
impl MelFilter {
    /// Sets up mel spectrogram parameters
    /// # Arguments
    ///
    /// + `sr` - sample rate
    /// + `window_size` - window size used for the spectrogram
    /// + `n_mel` - number of mel bins
    pub fn new(sr: usize, window_size: usize, n_mel: usize) -> Self {
        Self {
            sr,
            window_size,
            n_mel,
        }
    }
}
impl<F: 'static> Filter<F> for MelFilter
where
    F: Float + Euclid + Send + Sync + Mul + MulAssign + ScalarOperand,
{
    /// Returns the mel spectrogram for the given spectrogram
    /// # Arguments
    ///
    /// + `spectra` - the spectrogram
    fn apply_filter_in_place(&self, spectra: &mut Array2<F>) -> Array2<F> {
        let mel_filter: Array2<F> = self.create_filter();
        // S shape -> f x t
        // filter shape -> m x f
        // mel spec shape -> m x t
        // result: m x f dot f x t
        mel_filter.dot(spectra)
    }
    fn create_filter(&self) -> Array2<F> {
        let f_max: F = F::from(self.sr).unwrap() / F::from(2.0).unwrap();
        let fft_freqs: Array1<F> = rfft_freq(self.window_size, F::from(self.sr).unwrap());
        let mel_freqs: Array1<F> = mel_freq(self.n_mel + 2, f_max);
        let f_diffs: Array1<F> = mel_freqs.diff(1, Axis(0));
        let ramps: Array2<F> =
            Array2::from_shape_fn((mel_freqs.len(), fft_freqs.len()), |(i, j)| {
                mel_freqs[i] - fft_freqs[j]
            });
        let mut weights: Array2<F> = Array2::zeros((self.n_mel, 1 + self.window_size / 2));
        for i in 0..self.n_mel {
            let lower = -ramps.index_axis(Axis(0), i).to_owned() / f_diffs[i];
            let upper = ramps.index_axis(Axis(0), i + 2).to_owned() / f_diffs[i + 1];
            let mut row = weights.slice_mut(s![i, ..]);
            row.assign(&ArrayView::from(
                &lower
                    .iter()
                    .zip(upper.iter())
                    .map(|(&l, &u)| F::zero().max(l.min(u)))
                    .collect::<Vec<_>>(),
            ));
        }
        weights
    }
}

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

fn calculate_octave_space_distance<F>(
    n_chroma: usize,
    n_freqs: usize,
    frqbins: &ArrayBase<ndarray::OwnedRepr<F>, Dim<[usize; 1]>, F>,
) -> ArrayBase<ndarray::OwnedRepr<F>, Dim<[usize; 2]>, F>
where
    F: Float + Euclid,
{
    let chroma_range = Array1::from_iter((0..n_chroma).map(|x| NumCast::from(x).unwrap()));
    let mut d = Array2::<F>::zeros((n_chroma, n_freqs));

    let n_chroma_f = F::from(n_chroma).unwrap();
    let n_chroma2 = n_chroma_f / F::from(2.0).unwrap();

    for i in 0..n_chroma {
        let target_bin = chroma_range[i];
        d.row_mut(i).assign(&frqbins.mapv(|f| {
            // Circular distance calculation
            (f - target_bin + n_chroma2).rem_euclid(&n_chroma_f) - n_chroma2
        }));
    }
    d
}

fn apply_l2_normalization<F>(wts: &mut ArrayBase<ndarray::OwnedRepr<F>, Dim<[usize; 2]>, F>)
where
    F: Float,
{
    // L2 Normalization
    // This prevents the edge bins from being artificially boosted.
    for mut row in wts.axis_iter_mut(Axis(0)) {
        let l2_norm = row
            .fold(NumCast::from(0.0).unwrap(), |acc: F, &x| acc + x.powi(2))
            .sqrt();
        if l2_norm > NumCast::from(1e-10).unwrap() {
            row.mapv_inplace(|x| x / l2_norm);
        }
    }
}

fn apply_octave_weighing<F>(
    n_chroma: usize,
    frqbins: ArrayBase<ndarray::OwnedRepr<F>, Dim<[usize; 1]>, F>,
    n_chroma_f: F,
    wts: &mut ArrayBase<ndarray::OwnedRepr<F>, Dim<[usize; 2]>, F>,
) where
    F: Float + Euclid + Send + Sync + MulAssign,
{
    // Apply Octave Weighting (Slaney-style)
    // This emphasizes the mid-range (where musical notes actually live)
    let ctroct: F = hz_to_octs(&mut array![F::from(440.0).unwrap()], F::zero(), n_chroma)[0];
    let octwidth: F = F::from(2.0).unwrap();
    // Narrower width focuses on musical frequencies

    for (j, &f_oct) in frqbins.iter().enumerate() {
        let oct = f_oct / n_chroma_f;
        let w = (F::from(-0.5).unwrap() * ((oct - ctroct) / octwidth).powi(2)).exp();
        for i in 0..n_chroma {
            wts[[i, j]] *= w;
        }
    }
}

fn roll_rows_inplace<F>(arr: &mut Array2<F>, shift: isize)
where
    F: Float + Clone,
{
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
    fn reverse_rows<F>(arr: &mut Array2<F>, start: usize, end: usize)
    where
        F: Float + Clone,
    {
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
