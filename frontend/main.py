from ._backend import librosa_alternative_backend as backend  # type: ignore

import matplotlib.pyplot as plt
import numpy as np
from numpy.typing import NDArray
from typing import Optional
import sys
from . import features, audio_io, utils


def _frames_to_samples(
    frame_id: NDArray[np.int_], hop_length: int, n_fft: Optional[int] = None
) -> NDArray[np.int_]:
    """Convert frame indices to sample indices."""
    offset = 0 if n_fft is None else int(n_fft // 2)
    return (np.asanyarray(frame_id) * hop_length + offset).astype(int)


def _samples_to_time(sample_id: NDArray[np.int_], sr: float):
    """Convert sample indices to time in seconds."""
    return np.asanyarray(sample_id) / float(sr)


def _frames_to_time(
    frame_id: NDArray[np.int_],
    hop_length: int,
    sr: float,
    n_fft: Optional[int] = None,
):
    """Convert frame indices to time in seconds."""
    return _samples_to_time(
        _frames_to_samples(frame_id, hop_length, n_fft), sr
    )


def _db_scale(spec: NDArray[np.float64], max_db: float) -> NDArray[np.float64]:
    spec_db = 10.0 * (
        np.log10(np.maximum(1e-10, np.abs(spec)))
        - np.log10(np.maximum(1e-10, np.max(spec)))
    )
    return np.maximum(spec_db, spec_db.max() - max_db)


def visualize():
    """Incredibly basic visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    nfft = 2**12
    hop_size = nfft // 2
    spec = backend.create_spectrogram(samples, sample_rate, nfft, hop_size)
    times = _frames_to_time(np.arange(spec.shape[1]), hop_size, sample_rate, nfft)
    freqs = np.fft.rfftfreq(nfft, d=1/sample_rate)
    S_db = _db_scale(spec, max_db=60.0)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    im = ax.pcolormesh(times, freqs, S_db, cmap="inferno")
    fig.suptitle("Spectrogram")
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    fig.savefig("spectrogram.png")


# TODO fix the plot axis and labels
def visualize_chroma():
    """Incredibly basic chromagram visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    nfft = 2**10
    hop_size = nfft // 2
    spec = backend.create_spectrogram(samples, sample_rate, nfft, hop_size)
    n_chroma = 12
    chroma = backend.create_chroma_fft(spec, n_chroma, nfft, sample_rate, True)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    times = _frames_to_time(np.arange(chroma.shape[1]), hop_size, sample_rate, nfft)
    freqs = np.arange(n_chroma)
    normal = chroma / np.max(chroma)
    im = ax.pcolormesh(times, freqs, normal, cmap="inferno")
    fig.suptitle("Chromagram")
    fig.colorbar(im, label="Intensity")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Chroma")
    ax.set_yticks(
        range(0, n_chroma),
        labels=[
            "C",
            "C#",
            "D",
            "D#",
            "E",
            "F",
            "F#",
            "G",
            "G#",
            "A",
            "A#",
            "B",
        ],
    )
    fig.savefig("spectrogram.png")


def visualize_mel():
    """Incredibly basic visualization"""
    filename = sys.argv[1]
    load_result = audio_io.load_file(filename)
    if load_result is None:
        return
    samples, sample_rate = load_result
    nfft = 2**12
    hop_size = nfft // 2
    spec = features.create_spectrogram(samples, sample_rate, nfft, hop_size)
    n_mel = 128
    mel = features.create_mel_spectrogram(spec, n_mel, nfft, sample_rate)
    max_f = sample_rate // 2
    mel_freqs = utils.mel_frequencies(n_mel, max_f)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    times = _frames_to_time(
        np.arange(spec.shape[1]), hop_size, sample_rate, nfft
    )
    S_db = _db_scale(mel, max_db=60.0)
    im = ax.pcolormesh(times, mel_freqs, S_db, cmap="inferno")
    fig.suptitle("Mel Spectrogram")
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    fig.savefig("spectrogram.png")
    Dt = hop_size / sample_rate
    time_s = spec.shape[1] * Dt
    print(time_s, times[-1])
    print(times[0])
    print(Dt, times[1])


def main():
    """Command line arguments: main [audio file path]"""
    visualize()
    plt.show()


if __name__ == "__main__":
    main()
