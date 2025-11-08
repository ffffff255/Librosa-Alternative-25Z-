use backend::{
    fft::create_spectrogram,
    io::{SamplesInfo, load_file},
};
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
    let mut samples_info = load_file("/home/sikora/Downloads/440hz.wav").unwrap();
    create_spectrogram(&mut samples_info, 1024, 512);
}
