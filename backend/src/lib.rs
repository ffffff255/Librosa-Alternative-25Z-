use rustfft::num_complex::Complex;
pub mod fft;
pub mod io;
pub mod utils;

#[cfg(feature = "f32")]
type Real = f32;

#[cfg(not(feature = "f32"))] // default
type Real = f64;

type ComplexReal = Complex<Real>;
#[cfg(feature = "python")]
pub mod python;
