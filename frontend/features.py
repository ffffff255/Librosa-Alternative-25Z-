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

    :param samples: Sequence of complex audio samples.
    :type samples: Sequence[backend.LocalComplex]  # noqa: E501
    :param sample_rate: Sample rate of the audio in Hz.
    :type sample_rate: int
    :param window_size: Size of the analysis window in samples.
    :type window_size: int
    :param hop_size: Number of samples to advance between frames.
    :type hop_size: int
    :return: 2D spectrogram array with shape (time_frames, frequency_bins).
    :rtype: ndarray[tuple[int, int], dtype[float64]]  # noqa: E501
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

    :param spectra: 2D spectrogram array with shape (time_frames, frequency_bins).  # noqa: E501
    :type spectra: ndarray[tuple[int, int], dtype[float64]]  # noqa: E501
    :param n_mel: Number of mel bands to generate.
    :type n_mel: int
    :param n_fft: FFT size used to compute the input spectrogram.
    :type n_fft: int
    :param sr: Sample rate of the audio in Hz.
    :type sr: int
    :return: 2D mel spectrogram array with shape (time_frames, n_mel).
    :rtype: ndarray[tuple[int, int], dtype[float64]]  # noqa: E501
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

    :param spectra: 2D spectrogram array with shape (time_frames, frequency_bins).  # noqa: E501
    :type spectra: ndarray[tuple[int, int], dtype[float64]]  # noqa: E501
    :param n_chroma: Number of chroma bins (typically 12).
    :type n_chroma: int
    :param n_fft: FFT size used to compute the input spectrogram.
    :type n_fft: int
    :param sr: Sample rate of the audio in Hz.
    :type sr: int
    :param base_c: If True, base the chromagram on C; otherwise use A. Defaults to True.  # noqa: E501
    :type base_c: bool
    :return: 2D chromagram array with shape (time_frames, n_chroma).
    :rtype: ndarray[tuple[int, int], dtype[float64]]  # noqa: E501
    """
    return backend.create_chroma_fft(spectra, n_chroma, n_fft, sr, base_c)
