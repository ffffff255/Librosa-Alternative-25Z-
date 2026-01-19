from numpy import dtype, float64, ndarray

from ._backend import (
    librosa_alternative_backend as backend,  # type: F821 # pyright: ignore[reportAttributeAccessIssue]  # noqa: E501, RUF100
)


def create_spectrogram(
    samples: ndarray[tuple[int], dtype[float64]],
    sample_rate: int,
    window_size: int,
    hop_size: int,
) -> ndarray[tuple[int, int], dtype[float64]]:
    """Create a spectrogram from complex-valued audio samples.

    Computes a short-time Fourier transform (STFT) spectrogram from the
    provided complex audio samples using the specified window and hop sizes.

    :param samples: Array of complex audio samples.
    :type samples: ndarray[tuple[int], dtype[float64]]
    :param sample_rate: Sample rate of the audio in Hz.
    :type sample_rate: int
    :param window_size: Size of the analysis window in samples.
    :type window_size: int
    :param hop_size: Number of samples to advance between frames.
    :type hop_size: int
    :return: 2D spectrogram array with shape (time_frames, frequency_bins).
    :rtype: ndarray[tuple[int, int], dtype[float64]]
    """
    return backend.create_spectrogram(
        samples,
        sample_rate,
        window_size,
        hop_size,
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

    :param spectra: 2D spectrogram array with shape
      (time_frames, frequency_bins).
    :type spectra: ndarray[tuple[int, int], dtype[float64]]
    :param n_mel: Number of mel bands to generate.
    :type n_mel: int
    :param n_fft: FFT size used to compute the input spectrogram.
    :type n_fft: int
    :param sr: Sample rate of the audio in Hz.
    :type sr: int
    :return: 2D mel spectrogram array with shape (time_frames, n_mel).
    :rtype: ndarray[tuple[int, int], dtype[float64]]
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

    The chromagram values are normalised to a scale of [0, 1].

    :param spectra: 2D spectrogram array with shape
      (time_frames, frequency_bins).
    :type spectra: ndarray[tuple[int, int], dtype[float64]]
    :param n_chroma: Number of chroma bins (typically 12).
    :type n_chroma: int
    :param n_fft: FFT size used to compute the input spectrogram.
    :type n_fft: int
    :param sr: Sample rate of the audio in Hz.
    :type sr: int
    :param base_c: If True, base the chromagram on C; otherwise use A.
      Defaults to True.
    :type base_c: bool
    :return: 2D chromagram array with shape (time_frames, n_chroma).
    :rtype: ndarray[tuple[int, int], dtype[float64]]
    """
    chroma = backend.create_chroma_fft(spectra, n_chroma, n_fft, sr, base_c)
    # low-end backend apparently isn't faster than numpy here
    chroma /= chroma.max()
    return chroma
