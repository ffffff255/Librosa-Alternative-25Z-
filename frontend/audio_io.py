from typing import Sequence
from numpy import float64, ndarray, dtype
from ._backend import (
    librosa_alternative_backend as backend,  # type: ignore
)


def load_file(
    filepath: str,
) -> tuple[Sequence[float64], int] | None:
    """Load audio samples from a file.

    Loads audio data from the specified file path and returns the samples
    as a sequence of complex numbers.

    :param filepath: Path to the audio file to load.
    :type filepath: str
    :return: Tuple of (samples, sample_rate), or None if loading fails.
    :rtype: tuple[Sequence[librosa_alternative_backend.LocalComplex], int]
      | None
    """
    return backend.load_file(filepath)
