from typing import Sequence
import backend


def load_file(
    filepath: str,
) -> tuple[Sequence[backend.LocalComplex], int] | None:
    """Load audio samples from a file.

    Loads audio data from the specified file path and returns the samples
    as a sequence of complex numbers.

    Args:
        filepath: Path to the audio file to load.

    Returns:
        A sequence of LocalComplex samples, or None if loading fails.
    """
    return backend.load_file(filepath)
