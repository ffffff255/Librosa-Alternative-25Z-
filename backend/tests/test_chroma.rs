use librosa_alternative_backend::{
    fft::{ChromaFilter, Filter, create_spectrogram},
    io::load_file,
};
use ndarray::Array1;
// Note bins in base C
const C_NOTE: usize = 0;
const A_NOTE: usize = 9;
const DS_NOTE: usize = 3;

#[test]
fn chroma_detects_a440() {
    let max_bin = max_bin_of_wave("../testfiles/440hz.wav", false, 4096);
    // 1 is the bin the A4 Note will get to with this resolution
    assert_eq!(max_bin, 0);
}
#[test]
fn chroma_detects_a440_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/440hz.wav", true, 4096);
    // With sufficient frequency resolution it does work correctly and returns an A_NOTE, however, its kinda pointless to go that high
    assert_eq!(max_bin, A_NOTE);
}
#[test]
fn chroma_detects_a440_base_c_odd_nfft() {
    let max_bin = max_bin_of_wave("../testfiles/440hz.wav", true, 4091);
    // With sufficient frequency resolution it does work correctly and returns an A_NOTE, however, its kinda pointless to go that high
    assert_eq!(max_bin, A_NOTE);
}
#[test]
fn chroma_detects_a520_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/520hz.wav", true, 4096);
    assert_eq!(max_bin, C_NOTE);
}
#[test]
fn chroma_detects_a260_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/260hz.wav", true, 4096);
    assert_eq!(max_bin, C_NOTE);
}
#[test]
fn chroma_detects_20khz_base_c() {
    let max_bin = max_bin_of_wave("../testfiles/20000hz.wav", true, 4096);
    // Technically above the 8th octave, but should be detected as D#
    assert_eq!(max_bin, DS_NOTE);
}

/// Utility function do make a non-full chromagram and get it's max bin
/// It only makes sense for single frequency files since that note should be dominant
fn max_bin_of_wave(filename: &str, base_c: bool, n_fft: usize) -> usize {
    use ndarray::Axis;
    let samples_info = load_file(filename).unwrap();
    let n_chroma = 12;
    let hop_size = n_fft / 2;
    let spectra = create_spectrogram(
        &Array1::from_vec(samples_info.samples).view(),
        n_fft,
        hop_size,
    )
    .to_owned();
    let cf = ChromaFilter::new(samples_info.sample_rate as usize, n_fft, n_chroma, base_c);
    spectra.mapv(|x| x * x);
    // Chroma filter
    let chroma = cf.apply_filter(&spectra.view());

    // Average over time
    let chroma_mean = chroma.mean_axis(Axis(1)).unwrap();

    // Find peak
    let (max_bin, _) = chroma_mean
        .indexed_iter()
        .filter(|(_, v)| v.is_finite()) // skip NaNs
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
        .expect("No valid values in chroma_mean");
    max_bin
}
