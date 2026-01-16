from . import audio_io, features, display
import matplotlib.pyplot as plt
import sys

def main():
    """Command line arguments: main [audio file path] [spectrogram type {"spec", "chroma", "mel"}]"""
    filename = sys.argv[1]
    try:
        spec_type = sys.argv[2]
    except IndexError:
        spec_type = "spec"
    samples, sample_rate = audio_io.load_file(filename)
    n_fft = 2**10
    hop = n_fft // 4
    spec = features.create_spectrogram(samples, sample_rate, n_fft, hop)
    display.display_figure(spec, n_fft, hop, sample_rate, savefile="spectrogram.png", spec_type=spec_type)
    plt.show()

if __name__ == "__main__":
    main()
