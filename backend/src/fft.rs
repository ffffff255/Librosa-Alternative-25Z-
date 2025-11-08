use crate::io::SamplesInfo;
use ndarray::{Array2, ArrayView1, s};
use rayon::iter::{
    IndexedParallelIterator, IntoParallelRefMutIterator, ParallelBridge, ParallelIterator,
};
use rustfft::{FftPlanner, num_complex::Complex};
use std::f64::consts::PI;
type Cf64 = Complex<f64>;

fn apply_hann_window(buffer: &mut [Cf64], window_size: &f64) {
    buffer.par_iter_mut().enumerate().for_each(|(idx, v)| {
        let hanning_val = (idx as f64 * PI / window_size).sin().powf(2.0);
        *v = *v * hanning_val;
    });
}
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
/// * `samples_info` - Sample buffer and sample rate
/// * `window_size` - Determines the window size for fft, typically 512 or 1024
/// * `hop_size` - Determines the window size for fft, typically half or 1/4 of window size
pub fn create_spectrogram(samples_info: &mut SamplesInfo, window_size: usize, hop_size: usize) {
    // Prepare the fft algorithm
    let mut planner: FftPlanner<f64> = FftPlanner::new();
    let fft = planner.plan_fft_forward(window_size);
    println!(
        "{}:{}",
        samples_info.samples.len(),
        samples_info.sample_rate
    );
    let row_amount = samples_info.samples.len() / hop_size;
    println!("{row_amount}");
    let mut spectrogram_vector = Array2::<Cf64>::zeros((row_amount, window_size));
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
    spectrogram_vector
        .slice(s![0, 0..20])
        .iter()
        .enumerate()
        .for_each(|(idx, &f)| {
            let freq = idx as u32 * samples_info.sample_rate / window_size as u32;
            println!("Freq: {}, Val: {}", freq, f.re);
        });
}
