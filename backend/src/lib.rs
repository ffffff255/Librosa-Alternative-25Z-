use pyo3::pymodule;
pub mod fft;
pub mod io;
pub mod utils;

#[cfg(feature = "f32")]
pub type Real = f32;

#[cfg(not(feature = "f32"))] // default
pub type Real = f64;

#[pymodule]
pub mod backend {
    use numpy::{Ix2, PyArray, PyArrayMethods};
    use pyo3::{Bound, Py, PyResult, Python, pyclass, pyfunction};
    use pyo3_stub_gen::{
        define_stub_info_gatherer,
        derive::{gen_stub_pyclass, gen_stub_pyfunction},
    };
    use rustfft::num_complex::Complex;

    use crate::{
        fft::{ChromaFilter, Filter, MelFilter, create_spectrogram},
        io::{SamplesInfo, load_file},
    };
    #[gen_stub_pyclass]
    #[pyclass]
    pub struct LocalComplex {
        pub re: f64,
        pub im: f64,
    }
    // Doing it the other way would create conflicting implementations
    #[allow(clippy::from_over_into)]
    impl Into<Complex<f64>> for LocalComplex {
        fn into(self) -> Complex<f64> {
            Complex {
                re: self.re,
                im: self.im,
            }
        }
    }
    impl From<Complex<f64>> for LocalComplex {
        fn from(value: Complex<f64>) -> Self {
            Self {
                re: value.re,
                im: value.im,
            }
        }
    }
    impl From<&Complex<f64>> for LocalComplex {
        fn from(value: &Complex<f64>) -> Self {
            Self {
                re: value.re,
                im: value.im,
            }
        }
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "load_file")]
    pub fn load_file_python_wrapper(path: String) -> PyResult<(Vec<LocalComplex>, u32)> {
        let SamplesInfo {
            samples,
            sample_rate,
        } = load_file(&path)?;
        Ok((samples.iter().map(|v| v.into()).collect(), sample_rate))
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "create_spectrogram")]
    pub fn create_spectrogram_python_wrapper<'py>(
        py: Python<'py>,
        samples: Vec<Py<LocalComplex>>,
        sample_rate: u32,
        window_size: usize,
        hop_size: usize,
    ) -> Py<PyArray<f64, Ix2>> {
        let mut samples_info = SamplesInfo {
            samples: samples
                .iter()
                .map(|v| {
                    let cf64 = v.borrow(py);
                    Complex {
                        re: cf64.re,
                        im: cf64.im,
                    }
                })
                .collect(),
            sample_rate,
        };
        let spec = create_spectrogram(&mut samples_info, window_size, hop_size);
        PyArray::from_owned_array(py, spec).unbind()
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "create_chroma_fft")]
    pub fn create_chromagram_python_wrapper<'py>(
        py: Python<'py>,
        s: Bound<'py, PyArray<f64, Ix2>>,
        n_chroma: usize,
        n_fft: usize,
        sr: usize,
        base_c: bool,
    ) -> Py<PyArray<f64, Ix2>> {
        let cf = ChromaFilter::new(sr, n_fft, n_chroma, base_c);

        // Clone since we don't want to modify the users spectrogram
        PyArray::from_owned_array(py, cf.apply_filter(&mut s.to_owned_array().clone())).unbind()
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "create_mel_fft")]
    pub fn create_mel_spectrogram_python_wrapper<'py>(
        py: Python<'py>,
        s: Bound<'py, PyArray<f64, Ix2>>,
        n_mel: usize,
        n_fft: usize,
        sr: usize,
    ) -> Py<PyArray<f64, Ix2>> {
        let cf = MelFilter::new(sr, n_fft, n_mel);
        PyArray::from_owned_array(
            py,
            // Clone since we don't want to modify the users spectrogram
            cf.apply_filter(&mut s.to_owned_array().clone()),
        )
        .unbind()
    }
    define_stub_info_gatherer!(stub_info);
}
