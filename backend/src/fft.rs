use crate::utils::{hz_to_octs, mel_freq, rfft_freq};
use crate::{ComplexReal, Real};
use ndarray::Array1;
use ndarray::prelude::*;
use ndarray::{Array2, ArrayView1, Axis};
use rayon::iter::{
    IndexedParallelIterator, IntoParallelIterator, IntoParallelRefIterator,
    IntoParallelRefMutIterator, ParallelIterator,
};
use rayon::slice::ParallelSlice;
use rustfft::FftPlanner;
use std::f64::consts::PI;

pub trait Filter {
    fn apply_filter(&self, spectra: &ArrayView2<Real>) -> Array2<Real>;
    fn create_filter(&self) -> Array2<Real>;
}
pub struct ChromaFilter {
    sr: usize,
    window_size: usize,
    n_chroma: usize,
    n_chroma_f: Real,
    base_c: bool,
}
impl ChromaFilter {
    /// Sets up chromagram parameters
    /// # Arguments
    ///
    /// + `sr` - sample rate
    /// + `n_chroma` - number of chroma bins
    /// + `window_size` - window size used for the spectrogram
    /// + `base_c` - flag indicating wether the scales starts at A or C
    /// # Returns
    ///
    /// A new `ChromaFilter` instance
    pub fn new(sr: usize, window_size: usize, n_chroma: usize, base_c: bool) -> Self {
        Self {
            sr,
            window_size,
            n_chroma,
            // Raw unwrap since this has to be a numerical type
            n_chroma_f: n_chroma as Real,
            base_c,
        }
    }
}
impl Filter for ChromaFilter {
    /// Creates the filterbank for a spectrogram with given parameters
    /// # Returns
    ///
    /// A 2D array representing the chroma filterbank
    fn create_filter(&self) -> Array2<Real> {
        // TODO clean this up a bit
        let n_freqs = 1 + self.window_size / 2;
        let freqs: Array1<Real> = Array1::linspace(0.0, self.sr as Real / 2.0, n_freqs);

        //  Map frequencies to octaves, but handle the 0Hz (DC) case
        let frqbins = hz_to_octs(&freqs, 0.0, self.n_chroma).mapv(|x| x * self.n_chroma_f);

        // Calculate distances in octave space
        let mut d = calculate_octave_space_distance(self.n_chroma, n_freqs, &frqbins);

        // Apply Gaussian weights
        // We use a fixed sigma (0.1 in octave space is common) instead of variable bin widths
        // to keep the filter response consistent across the spectrum.
        let sigma = 0.1 * self.n_chroma_f;
        d.par_mapv_inplace(|x| (-0.5 * (1.1 * x / sigma).powi(2)).exp());

        apply_octave_weighing(self.n_chroma, frqbins, self.n_chroma_f, &mut d);

        apply_l2_normalization(&mut d);

        if self.base_c {
            // Shift from A (default) to C
            let shift = 3 * (self.n_chroma as isize / 12);
            roll_rows_inplace(&mut d, shift);
        }

        d
    }

    /// Creates a chromagram for a given spectrogram
    /// # Arguments
    ///
    /// + `spectra` - the spectrogram
    /// # Returns
    ///
    /// A 2D array representing the chromagram
    fn apply_filter(&self, spectra: &ArrayView2<Real>) -> Array2<Real> {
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
    /// # Returns
    ///
    /// A new `MelFilter` instance
    pub fn new(sr: usize, window_size: usize, n_mel: usize) -> Self {
        Self {
            sr,
            window_size,
            n_mel,
        }
    }
}
impl Filter for MelFilter {
    /// Returns the mel spectrogram for the given spectrogram
    /// # Arguments
    ///
    /// + `spectra` - the spectrogram
    /// # Returns
    ///
    /// A 2D array representing the mel spectrogram
    fn apply_filter(&self, spectra: &ArrayView2<Real>) -> Array2<Real> {
        let mel_filter: Array2<Real> = self.create_filter();
        // S shape -> f x t
        // filter shape -> m x f
        // mel spec shape -> m x t
        // result: m x f dot f x t
        mel_filter.dot(spectra)
    }
    /// Creates the mel-scale filterbank
    /// # Returns
    ///
    /// A 2D array representing the mel filterbank weights
    fn create_filter(&self) -> Array2<Real> {
        let srf = self.sr as Real;
        let f_max = srf / 2.0;
        let fft_freqs = rfft_freq(self.window_size, srf);
        let mel_freqs = mel_freq(self.n_mel + 2, f_max);
        let f_diffs = mel_freqs.diff(1, Axis(0));
        let ramps = Array2::from_shape_fn((mel_freqs.len(), fft_freqs.len()), |(i, j)| {
            mel_freqs[i] - fft_freqs[j]
        });
        let data: Vec<Real> = (0..self.n_mel)
            .into_par_iter()
            .flat_map(|i: usize| {
                let lower = ramps.index_axis(Axis(0), i);
                let upper = ramps.index_axis(Axis(0), i + 2);
                lower
                    .iter()
                    .zip(upper.iter())
                    .map(|(&l, &u)| (0.0 as Real).max((-l / f_diffs[i]).min(u / f_diffs[i + 1])))
                    .collect::<Vec<_>>()
            })
            .collect();
        Array2::from_shape_vec((self.n_mel, 1 + self.window_size / 2), data).unwrap()
    }
}

/// Computes the Hann window values
/// # Arguments
/// + `window_size` - the window size to use
fn compute_hann_window(window_size: usize) -> Array1<Real> {
    let window_size_f = window_size as Real;
    Array1::from_vec(
        (0..window_size)
            .into_par_iter()
            .map(|idx| (idx as Real * PI / (window_size_f - 1.0)).sin().powf(2.0))
            .collect::<Vec<Real>>(),
    )
}

/// Calculates the magnitude for each value in a buffer, replacing the original value
/// # Arguments
/// + `buffer` - the buffer to perform the calculation for
fn convert_complex_to_magnitude(buffer: &mut [ComplexReal]) {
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
/// # Returns
///
/// A 2D array representing the spectrogram with shape (time_frames, frequency_bins)
pub fn create_spectrogram(
    samples: &ArrayView1<Real>,
    window_size: usize,
    hop_size: usize,
) -> Array2<Real> {
    // Prepare the fft algorithm
    let mut planner: FftPlanner<Real> = FftPlanner::new();
    let fft = planner.plan_fft_forward(window_size);
    let hann_window = compute_hann_window(window_size);
    // Map samples to complex
    let complex_samples: Vec<ComplexReal> = samples
        .into_par_iter()
        .map(|f| ComplexReal { re: *f, im: 0.0 })
        .collect();
    let windows: Vec<Array1<f64>> = complex_samples
        .par_windows(window_size)
        .step_by(hop_size)
        .map(|f| {
            let mut buffer_slice = f.to_vec();
            // Can't just use .dot since fft needs a vec
            buffer_slice
                .iter_mut()
                .zip(hann_window.iter())
                .for_each(|(b, v)| {
                    *b *= v;
                });
            fft.process(&mut buffer_slice);
            convert_complex_to_magnitude(&mut buffer_slice);
            Array1::from_vec(
                buffer_slice[..(window_size / 2) + 1]
                    .par_iter()
                    .map(|f| f.re)
                    .collect(),
            )
        })
        .collect();
    let mut spectrogram_vector = ndarray::stack(
        Axis(0),
        &windows.iter().map(|a| a.view()).collect::<Vec<_>>(),
    )
    .unwrap();

    spectrogram_vector.reverse_axes();
    spectrogram_vector
}

fn calculate_octave_space_distance(
    n_chroma: usize,
    n_freqs: usize,
    frqbins: &Array1<Real>,
) -> Array2<Real> {
    let chroma_range = Array1::from_iter(0..n_chroma);
    let mut d = Array2::<Real>::zeros((n_chroma, n_freqs));

    let n_chroma_f = n_chroma as Real;
    let n_chroma2 = n_chroma_f / 2.0;

    for i in 0..n_chroma {
        let target_bin = chroma_range[i];
        d.row_mut(i).assign(&frqbins.mapv(|f| {
            // Circular distance calculation
            (f - target_bin as Real + n_chroma2).rem_euclid(n_chroma_f) - n_chroma2
        }));
    }
    d
}

fn apply_l2_normalization(wts: &mut Array2<Real>) {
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
    frqbins: Array1<Real>,
    n_chroma_f: Real,
    wts: &mut Array2<Real>,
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

fn roll_rows_inplace(arr: &mut Array2<Real>, shift: isize) {
    let n_rows = arr.nrows() as isize;
    if n_rows == 0 {
        return;
    }

    // normalize shift to 0..n_rows-1
    let k = ((shift % n_rows) + n_rows) % n_rows;

    if k == 0 {
        return;
    }

    reverse_rows(arr, 0, k as usize);
    reverse_rows(arr, k as usize, n_rows as usize);
    reverse_rows(arr, 0, n_rows as usize);
}
// helper to reverse rows in range [start..end)
// Copies are necessary here unfortunately
fn reverse_rows(arr: &mut Array2<Real>, start: usize, end: usize) {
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
