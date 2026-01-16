use pyo3::pymodule;

#[pymodule]
pub mod librosa_alternative_backend {
    use ndarray::Array1;
    use numpy::{Ix1, Ix2, PyArray, PyArrayMethods};
    use pyo3::{Bound, Py, PyResult, Python, pyclass, pyfunction};
    use pyo3_stub_gen::{
        define_stub_info_gatherer,
        derive::{gen_stub_pyclass, gen_stub_pyfunction},
    };
    use rustfft::num_complex::Complex;

    use crate::{
        Real,
        fft::{ChromaFilter, Filter, MelFilter, create_spectrogram},
        io::{SamplesInfo, load_file},
        utils::mel_freq,
    };
    #[pyclass]
    #[gen_stub_pyclass]
    #[derive(Clone, Copy)]
    pub struct LocalComplex {
        pub re: Real,
        pub im: Real,
    }
    // Doing it the other way would create conflicting implementations
    #[allow(clippy::from_over_into)]
    impl Into<Complex<Real>> for LocalComplex {
        fn into(self) -> Complex<Real> {
            Complex {
                re: self.re,
                im: self.im,
            }
        }
    }
    impl From<Complex<Real>> for LocalComplex {
        fn from(value: Complex<Real>) -> Self {
            Self {
                re: value.re,
                im: value.im,
            }
        }
    }
    impl From<&Complex<Real>> for LocalComplex {
        fn from(value: &Complex<Real>) -> Self {
            Self {
                re: value.re,
                im: value.im,
            }
        }
    }
    impl From<Real> for LocalComplex {
        fn from(value: Real) -> Self {
            Self { re: value, im: 0.0 }
        }
    }
    impl From<&Real> for LocalComplex {
        fn from(value: &Real) -> Self {
            Self {
                re: *value,
                im: 0.0,
            }
        }
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "load_file")]
    pub fn load_file_python_wrapper<'py>(
        py: Python<'py>,
        path: String,
    ) -> PyResult<(Py<PyArray<Real, Ix1>>, u32)> {
        let SamplesInfo {
            samples,
            sample_rate,
        } = load_file(&path)?;
        Ok((
            PyArray::from_owned_array(py, Array1::from_vec(samples)).unbind(),
            sample_rate,
        ))
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "create_spectrogram")]
    pub fn create_spectrogram_python_wrapper<'py>(
        py: Python<'py>,
        samples: Bound<'py, PyArray<Real, Ix1>>,
        _sample_rate: u32,
        window_size: usize,
        hop_size: usize,
    ) -> Py<PyArray<Real, Ix2>> {
        let spec = create_spectrogram(&samples.readonly().as_array(), window_size, hop_size);
        PyArray::from_owned_array(py, spec).unbind()
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "create_chroma_fft")]
    pub fn create_chromagram_python_wrapper<'py>(
        py: Python<'py>,
        s: Bound<'py, PyArray<Real, Ix2>>,
        n_chroma: usize,
        n_fft: usize,
        sr: usize,
        base_c: bool,
    ) -> Py<PyArray<Real, Ix2>> {
        let cf = ChromaFilter::new(sr, n_fft, n_chroma, base_c);

        PyArray::from_owned_array(py, cf.apply_filter(&s.readonly().as_array())).unbind()
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "create_mel_fft")]
    pub fn create_mel_spectrogram_python_wrapper<'py>(
        py: Python<'py>,
        s: Bound<'py, PyArray<Real, Ix2>>,
        n_mel: usize,
        n_fft: usize,
        sr: usize,
    ) -> Py<PyArray<Real, Ix2>> {
        let cf = MelFilter::new(sr, n_fft, n_mel);
        PyArray::from_owned_array(py, cf.apply_filter(&s.readonly().as_array())).unbind()
    }
    #[gen_stub_pyfunction]
    #[pyfunction(name = "mel_frequencies")]
    pub fn mel_freq_python_wrapper<'py>(
        py: Python<'py>,
        n_mel: usize,
        f_max: Real,
    ) -> Py<PyArray<Real, Ix1>> {
        PyArray::from_owned_array(py, mel_freq(n_mel, f_max)).unbind()
    }
    define_stub_info_gatherer!(stub_info);
}
