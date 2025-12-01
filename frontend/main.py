import backend
import matplotlib.pyplot as plt
import numpy as np
import sys


# Incredibly basic visualization
def visualize():
    filename = sys.argv[1]
    samples, sample_rate = backend.load_file(filename)
    spec = backend.create_spectrogram(samples, sample_rate, 2048, 1024).T[:][
        0:1024
    ]
    S_db = 20 * np.log10(spec + 1e-10)
    fig, axs = plt.subplots(2, 1, figsize=(10, 4), layout="constrained")
    axs[0].imshow(spec)

    im = axs[1].imshow(S_db, origin="lower", aspect="auto", cmap="inferno")
    fig.colorbar(im, label="Amplitude [dB]")
    axs[1].set_xlabel("Time")
    axs[1].set_ylabel("Frequency bin")
    plt.show()
    fig.savefig("spectrogram.png")


def main():
    visualize()
    # print("Hello from python")


if __name__ == "__main__":
    main()
