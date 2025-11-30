import backend
import matplotlib.pyplot as plt
import numpy as np


# Incredibly basic visualization
def visualize():
    filename = "/home/sikora/Music/ivri/1-tower of memories-ivri-Album - tower of memories.flac"
    samples, sample_rate = backend.load_file(filename)
    spec = backend.create_spectrogram(samples, sample_rate, 2048, 1024).T[:][
        0:1024
    ]
    S_db = 20 * np.log10(spec + 1e-10)
    fig, ax = plt.subplots()
    im = ax.imshow(spec)

    plt.figure(figsize=(10, 4))
    plt.imshow(S_db, origin="lower", aspect="auto", cmap="viridis")
    plt.colorbar(label="Amplitude [dB]")
    plt.xlabel("Time")
    plt.ylabel("Frequency bin")
    plt.savefig("spectrogram.png")


def main():
    visualize()
    # print("Hello from python")


if __name__ == "__main__":
    main()
