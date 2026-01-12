use ndarray::Array1;
pub fn hz_to_octs(
    freqs: &mut ndarray::Array1<f64>,
    tuning: f64,
    bins_per_octave: usize,
) -> Array1<f64> {
    let a440 = 440.0 * (2.0f64).powf(tuning / bins_per_octave as f64);
    // TODO maybe paralelize this
    freqs.map(|freq| (freq / (a440 / 16.0)).log2())
}
