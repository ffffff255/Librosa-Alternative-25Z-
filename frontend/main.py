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


def main():
    """Command line arguments: main.py [audio file path]"""
    visualize()


if __name__ == "__main__":
    main()
