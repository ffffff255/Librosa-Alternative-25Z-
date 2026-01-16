from ._backend import librosa_alternative_backend as backend  # type: ignore

import matplotlib.pyplot as plt
import numpy as np
import sys
from . import features, audio_io


def visualize():
    """Incredibly basic visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    nfft = 2**12
    hop_size = nfft // 2
    spec = backend.create_spectrogram(samples, sample_rate, nfft, hop_size)
    Dt = hop_size / sample_rate
    time_s = spec.shape[1] * Dt
    max_f = sample_rate // 2
    Df = max_f / spec.shape[0]
    S_db = 20 * np.log10(spec + 1e-10)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    im = ax.imshow(
        S_db,
        origin="lower",
        aspect="auto",
        cmap="inferno",
        extent=(0, time_s, -0.5 * Df, max_f - 0.5 * Df),
    )
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)
    print(set(np.argmax(S_db, 0) * Df))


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
    print(chroma.shape)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    Dt = hop_size / sample_rate
    time_s = spec.shape[1] * Dt
    normal = chroma / np.max(chroma)
    im = ax.imshow(
        normal,
        origin="lower",
        aspect="auto",
        cmap="inferno",
        extent=(0, time_s, -0.5, n_chroma - 0.5),
        interpolation="nearest",
    )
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
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)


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

    mel = features.create_mel_spectrogram(spec, 40, nfft, sample_rate)
    Dt = hop_size / sample_rate
    time_s = spec.shape[1] * Dt
    max_f = sample_rate // 2
    Df = max_f / spec.shape[0]
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    im = ax.imshow(
        mel,
        origin="lower",
        aspect="auto",
        cmap="inferno",
        extent=(0, time_s, -0.5 * Df, max_f - 0.5 * Df),
    )
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)


def main():
    """Command line arguments: main.py [audio file path]"""
    visualize_mel()


if __name__ == "__main__":
    main()
