from typing import Sequence

from numpy import float64, ndarray, dtype
import backend


def create_spectrogram(
    samples: Sequence[backend.LocalComplex],
    sample_rate: int,
    window_size: int,
    hop_size: int,
) -> ndarray[tuple[int, int], dtype[float64]]:
    """Create a spectrogram from complex-valued audio samples.

    Computes a short-time Fourier transform (STFT) spectrogram from the
    provided complex audio samples using the specified window and hop sizes.

    Args:
        samples: Sequence of complex audio samples.
        sample_rate: Sample rate of the audio in Hz.
        window_size: Size of the analysis window in samples.
        hop_size: Number of samples to advance between frames.

    Returns:
        2D spectrogram array with shape (time_frames, frequency_bins).
    """
    return backend.create_spectrogram(
        samples, sample_rate, window_size, hop_size
    )


def create_mel_spectrogram(
    spectra: ndarray[tuple[int, int], dtype[float64]],
    n_mel: int,
    n_fft: int,
    sr: int,
) -> ndarray[tuple[int, int], dtype[float64]]:
    """Convert a linear spectrogram to mel scale.

    Applies a mel-scale filterbank to the input spectrogram, converting
    from linear frequency to mel frequency which better matches human
    perception of pitch.

    Args:
        spectra: 2D spectrogram array with shape (time_frames, frequency_bins).
        n_mel: Number of mel bands to generate.
        n_fft: FFT size used to compute the input spectrogram.
        sr: Sample rate of the audio in Hz.

    Returns:
        2D mel spectrogram array with shape (time_frames, n_mel).
    """
    return backend.create_mel_fft(spectra, n_mel, n_fft, sr)


def create_chromagram(
    spectra: ndarray[tuple[int, int], dtype[float64]],
    n_chroma: int,
    n_fft: int,
    sr: int,
    base_c: bool = True,
) -> ndarray[tuple[int, int], dtype[float64]]:
    """Create a chromagram from a spectrogram.

    Maps a spectrogram onto the 12 pitch classes (chromatic scale) by
    aggregating energy in each semitone, useful for music analysis tasks.

    Args:
        spectra: 2D spectrogram array with shape (time_frames, frequency_bins).
        n_chroma: Number of chroma bins (typically 12).
        n_fft: FFT size used to compute the input spectrogram.
        sr: Sample rate of the audio in Hz.
        base_c: If True, base the chromagram on C; otherwise use A.

    Returns:
        2D chromagram array with shape (time_frames, n_chroma).
    """
    return backend.create_chroma_fft(spectra, n_chroma, n_fft, sr, base_c)
