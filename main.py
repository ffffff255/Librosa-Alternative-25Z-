import sys

import matplotlib.pyplot as plt
from librosa_alternative import audio_io, display, features  # type: F821


def main() -> None:
    """Example script using the library.
    Command line arguments:
    main [audio file path] [spectrogram type {"spec", "chroma", "mel"}]
    """
    filename = sys.argv[1]
    try:
        spec_type = sys.argv[2]
    except IndexError:
        spec_type = "spec"
    result = audio_io.load_file(filename)
    if result is None:
        print("Could not load file")
        return
    samples, sample_rate = result
    n_fft = 2**10
    hop = n_fft // 4
    spec = features.create_spectrogram(samples, sample_rate, n_fft, hop)
    match spec_type:
        case "chroma":
            spec = features.create_chromagram(
                spec,
                n_chroma=12,
                n_fft=n_fft,
                sr=sample_rate,
            )
        case "mel":
            spec = features.create_mel_spectrogram(
                spec,
                n_mel=128,
                n_fft=n_fft,
                sr=sample_rate,
            )
    display.display_figure(
        spec,
        n_fft,
        hop,
        sample_rate,
        savefile="spectrogram.png",
        spec_type=spec_type,  # pyright: ignore[reportArgumentType]
    )
    plt.show()


if __name__ == "__main__":
    main()
