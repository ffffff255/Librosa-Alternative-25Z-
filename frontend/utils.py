from numpy import dtype, float64, ndarray

from ._backend import (
    librosa_alternative_backend as backend,  # type: F821 # pyright: ignore[reportAttributeAccessIssue]  # noqa: E501, RUF100
)


def mel_frequencies(
    n_mel: int,
    f_max: float,
) -> ndarray[tuple[int, int], dtype[float64]]:
    """Compute an array of acoustic frequencies tuned to the mel scale.

    Uses the HTK formula to convert Hz to mel and back to Hz.

    :param n_mel: Number of mel bins.
    :type n_mel: int > 0
    :param f_max: Maximum frequency (Hz).
    :type f_max: float >= 0
    :return: Vector of `n_mels` frequencies in Hz
    uniformly spaced on the Mel axis.
    :rtype: ndarray[tuple[int, int], dtype[float64]]
    """
    return backend.mel_frequencies(n_mel, f_max)
