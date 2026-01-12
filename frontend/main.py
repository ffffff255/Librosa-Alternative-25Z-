import backend
import matplotlib.pyplot as plt
import numpy as np
import sys


def visualize():
    """Incredibly basic visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    spec = backend.create_spectrogram(samples, sample_rate, 2048, 1024).T[:][
        0:1024
    ]
    S_db = 20 * np.log10(spec + 1e-10)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    time_s = spec.shape[1] / sample_rate * 1024
    max_f = sample_rate / 2
    im = ax.imshow(
        S_db,
        origin="lower",
        aspect="auto",
        cmap="inferno",
        extent=[0, time_s, 0, max_f],
    )
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)


# TODO fix the plot axis and labels
def visualize_chroma():
    """Incredibly basic chromagram visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    nfft = 4096 * 2
    spec = backend.create_spectrogram(samples, sample_rate, nfft, nfft // 2).T[
        :
    ][: (nfft // 2) + 1]
    chroma = backend.create_chroma_fft(spec, 12, nfft, sample_rate, True)
    print(chroma.shape)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    time_s = spec.shape[1] / sample_rate * nfft
    max_f = sample_rate / 2
    normal = chroma / np.max(chroma)
    im = ax.imshow(
        chroma[:][:],
        origin="lower",
        aspect="auto",
        cmap="inferno",
        extent=[0, time_s, 0, max_f],
    )
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)


def main():
    """Command line arguments: main.py [audio file path]"""
    visualize_chroma()


if __name__ == "__main__":
    main()
