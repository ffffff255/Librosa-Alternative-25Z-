import backend
import matplotlib.pyplot as plt
import numpy as np
import sys


def visualize():
    """Incredibly basic visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    nfft = 2**12
    hop_size = nfft // 2
    spec = backend.create_spectrogram(samples, sample_rate, nfft, hop_size).T
    Dt = hop_size / sample_rate
    time_s = spec.shape[1] * Dt
    max_f = sample_rate
    Df = max_f / (spec.shape[0])
    S_db = 20 * np.log10(spec[:spec.shape[0]//2][:] + 1e-10)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    im = ax.imshow(
        S_db,
        origin="lower",
        aspect="auto",
        cmap="inferno",
        extent=[0, time_s, -0.5*Df, max_f//2-0.5*Df],
    )
    fig.colorbar(im, label="Amplitude [dB]")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Frequency [Hz]")
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)
    print(set(np.argmax(S_db, 0)*Df))


# TODO fix the plot axis and labels
def visualize_chroma():
    """Incredibly basic chromagram visualization"""
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    nfft = 2**10
    hop_size = nfft // 2
    spec = backend.create_spectrogram(samples, sample_rate, nfft, hop_size).T[
        :
    ][: (nfft // 2) + 1]
    n_chroma = 12
    chroma = backend.create_chroma_fft(spec, n_chroma, nfft, sample_rate, True)
    print(chroma.shape)
    fig, ax = plt.subplots(figsize=(10, 4), layout="constrained")
    Dt = hop_size / sample_rate
    time_s = (spec.shape[1]) * Dt
    normal = chroma / np.max(chroma)
    im = ax.imshow(
        normal[:][:],
        origin="lower",
        aspect="auto",
        cmap="inferno",
        interpolation="nearest"
    )
    extent = im.get_extent()
    extent[0], extent[1] = 0, time_s
    im.set_extent(extent)
    fig.colorbar(im, label="Intensity")
    ax.set_xlabel("Time [s]")
    ax.set_ylabel("Chroma")
    ax.set_yticks(range(0, n_chroma), labels=["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"])
    plt.show()
    fig.savefig("spectrogram.png")
    print(time_s)


def main():
    """Command line arguments: main.py [audio file path]"""
    visualize()


if __name__ == "__main__":
    main()
