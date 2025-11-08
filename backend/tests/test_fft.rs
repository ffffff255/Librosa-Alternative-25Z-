use backend::{
    fft::create_spectrogram,
    io::{SamplesInfo, load_file},
};
use ndarray::{Axis, s};
use rustfft::num_complex::Complex;

#[test]
fn test_fft_result() {
    let mut samples_info = SamplesInfo {
        samples: vec![
            Complex {
                re: 10.0f64,
                im: 0.0f64
            };
            16
        ],
        sample_rate: 44100,
    };
    create_spectrogram(&mut samples_info, 1024, 512);
}
#[test]
fn test_fft_with_file() {
    // The file is a 440hz tone, so the most energy should be around there
    // The file is a 440hz tone, so the most energy should be around there
    let mut samples_info = load_file("/home/sikora/Downloads/440hz.wav").unwrap();
    let result = create_spectrogram(&mut samples_info, 1024, 512);
    // Ignore the last one since it isnt exactly a valid fragment
    result
        .axis_iter(ndarray::Axis(0))
        .take(result.len_of(Axis(0)) - 1)
        .for_each(|frame| {
            // Using only half of the values, since the values are almost mirrored
            let (idx, _) = frame
                .slice(s![0..512])
                .into_iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
                .unwrap();
            let min_freq_eps = samples_info.sample_rate as usize / 1024;
            let freq = idx * min_freq_eps;
            // println!("Freq: {}, Val: {}", freq, val);
            assert!((freq as i32 - 440 as i32).abs() < min_freq_eps as i32);
        });
}
