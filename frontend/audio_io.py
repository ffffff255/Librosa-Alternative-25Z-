from numpy import float64, ndarray, dtype
from ._backend import (
    librosa_alternative_backend as backend,  # type: ignore
)


def load_file(
    filepath: str,
) -> tuple[ndarray[tuple[int], dtype[float64]], int] | None:
    """Load audio samples from a file.

    Loads audio data from the specified file path and returns the samples
    as an ndarray of real numbers.

    :param filepath: Path to the audio file to load.
    :type filepath: str
    :return: Tuple of (samples, sample_rate), or None if loading fails.
    :rtype: tuple[ndarray[tuple[int], dtype[float64]], int]
      | None
    """
    return backend.load_file(filepath)
