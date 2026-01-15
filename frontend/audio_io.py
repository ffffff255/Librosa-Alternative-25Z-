from typing import Sequence
import backend


def load_file(
    filepath: str,
) -> tuple[Sequence[backend.LocalComplex], int] | None:
    """Load audio samples from a file.

    Loads audio data from the specified file path and returns the samples
    as a sequence of complex numbers.

    :param filepath: Path to the audio file to load.
    :type filepath: str
    :return: Tuple of (samples, sample_rate), or None if loading fails.
    :rtype: tuple[Sequence[backend.LocalComplex], int] | None  # noqa: E501
    """
    return backend.load_file(filepath)
