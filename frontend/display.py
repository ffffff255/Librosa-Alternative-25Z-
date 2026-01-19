from typing import Literal

import matplotlib.pyplot as plt
import numpy as np
from matplotlib.axes import Axes
from matplotlib.collections import QuadMesh
from matplotlib.colors import Colormap
from matplotlib.figure import Figure
from numpy import float64, int_
from numpy.typing import NDArray

from . import utils

A_NOTES = ["A", "A#", "B", "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#"]
C_NOTES = A_NOTES[3:] + A_NOTES[:3]
N_CHROMA = len(A_NOTES)
F64_MIN = np.finfo(float64).smallest_subnormal


def _frames_to_samples(
    frame_id: NDArray[int_],
    hop_length: int,
    n_fft: int | None = None,
) -> NDArray[int_]:
    """Convert frame indices to sample indices.

    Returns `frame_id` * `hop_length` + `offset`,

    where `offset` is `n_fft//2` or 0 if `n_fft` is None.
    """
    offset = 0 if n_fft is None else int(n_fft // 2)
    return (np.asanyarray(frame_id) * hop_length + offset).astype(int)


def _samples_to_time(
    sample_id: NDArray[int_],
    sr: float,
) -> NDArray[np.float64]:
    """Convert sample indices to time in seconds.

    Returns `sample_id` / `sr`."""
    return np.asanyarray(sample_id) / float(sr)


def _frames_to_time(
    frame_id: NDArray[int_],
    hop_length: int,
    sr: float,
    n_fft: int | None = None,
) -> NDArray[np.float64]:
    """Convert frame indices to time in seconds.

    See `_samples_to_time` and `_frames_to_samples`."""
    return _samples_to_time(
        _frames_to_samples(frame_id, hop_length, n_fft),
        sr,
    )


def _db_scale(spec: NDArray[float64], max_db: float) -> NDArray[float64]:
    """Convert power values to a relative decibel scale.

    Returns values in [+0 dB, -`max_db` dB] scale."""
    ref = np.log10(np.maximum(np.max(spec), F64_MIN))
    spec_db = 10.0 * (np.log10(np.maximum(np.abs(spec), F64_MIN)) - ref)
    return np.maximum(spec_db, -max_db)


def _do_create_display(
    spec: NDArray[float64],
    hop_size: int,
    sample_rate: int,
    n_fft: int,
    freqs: NDArray[float64],
    cmap: str | Colormap = "inferno",
    ax: Axes | None = None,
) -> QuadMesh:
    if ax is None:
        ax = plt.gca()
    elif not isinstance(ax, Axes):
        raise TypeError(
            "`ax` must be an instance of `matplotlib.axes.Axes`. "
            f"Found `type(axes)=={type(ax)}`",
        )
    times = _frames_to_time(
        np.arange(spec.shape[1]),
        hop_size,
        sample_rate,
        n_fft,
    )
    ax.set_xlabel("Time [s]")
    return ax.pcolormesh(times, freqs, spec, cmap=cmap)


def create_display(
    spec: NDArray[float64],
    n_fft: int,
    hop_size: int,
    sample_rate: int,
    max_db: float = 60.0,
    cmap: str | Colormap = "inferno",
    ax: Axes | None = None,
) -> QuadMesh:
    """Create a spectrogram display image.

    Returns a pyplot colormesh displaying the given spectrogram data
    in decibel scale: [+0 dB, -`max_db` dB].

    :param spec: 2D spectrogram array with dimensions (time, frequency).
    :type spec: NDArray[float64]
    :param n_fft: FFT window size.
    :type n_fft: int
    :param hop_size: Number of samples between frames.
    :type hop_size: int
    :param sample_rate: Audio sample rate in Hz.
    :type sample_rate: int
    :param max_db: Maximum displayed decibel range, default is 60.0.
    :type max_db: float, optional
    :param cmap: Matplotlib colormap for the image, default is "inferno".
    :type cmap: str or Colormap, optional
    :param ax: Axes to plot on, default is `plt.gca()`.
    :type ax: Axes, optional
    """
    freqs = np.fft.rfftfreq(n_fft, d=1 / sample_rate).astype(np.float64)
    s_db = _db_scale(spec, max_db)
    if ax is not None:
        ax.set_ylabel("Frequency [Hz]")
    return _do_create_display(
        s_db,
        hop_size,
        sample_rate,
        n_fft,
        freqs,
        cmap,
        ax,
    )


def create_display_chroma(
    chroma: NDArray[float64],
    n_fft: int,
    hop_size: int,
    sample_rate: int,
    n_chroma: int = N_CHROMA,
    base_c: bool = True,
    cmap: str | Colormap = "inferno",
    ax: Axes | None = None,
) -> QuadMesh:
    """Create a chromagram display image.

    Returns a pyplot colormesh displaying the given chromagram data
    in `n_chroma` chroma pitch frequency bins,
    with normalised intensity scale: [0, 1].

    :param chroma: 2D chromagram array with dimensions (time, chroma pitch).
    :type chroma: NDArray[float64]
    :param n_fft: FFT window size.
    :type n_fft: int
    :param hop_size: Number of samples between frames.
    :type hop_size: int
    :param sample_rate: Audio sample rate in Hz.
    :type sample_rate: int
    :param n_chroma: Amount of chroma pitch bins, default is 12.
    :type n_chroma: int, optional
    :param base_c: Whether to base the chromagram on C (True) or A (False),
        default is True (C).
    :type base_c: bool, optional
    :param cmap: Matplotlib colormap for the image, default is "inferno".
    :type cmap: str or Colormap, optional
    :param ax: Axes to plot on, default is `plt.gca()`.
    :type ax: Axes, optional
    """
    freqs = np.arange(n_chroma).astype(np.float64)
    if ax is not None:
        ax.set_ylabel("Chroma pitch")
        if n_chroma == N_CHROMA:
            ax.set_yticks(freqs, labels=C_NOTES if base_c else A_NOTES)
    return _do_create_display(
        chroma,
        hop_size,
        sample_rate,
        n_fft,
        freqs,
        cmap,
        ax,
    )


def create_display_mel(
    mel_spec: NDArray[float64],
    n_fft: int,
    hop_size: int,
    sample_rate: int,
    n_mel: int = 128,
    max_db: float = 60.0,
    cmap: str | Colormap = "inferno",
    ax: Axes | None = None,
) -> QuadMesh:
    """
    Create a mel spectrogram display image.

    Returns a pyplot colormesh displaying the given mel spectrogram data
    in `n_mel` mel scale frequency bins,
    with decibel scale: [+0 dB, -`max_db` dB].

    The frequencies are expressed in Hz, spaced evenly on the mel scale.

    :param spec: 2D spectrogram array with dimensions (time, frequency).
    :type spec: NDArray[float64]
    :param n_fft: FFT window size.
    :type n_fft: int
    :param hop_size: Number of samples between frames.
    :type hop_size: int
    :param sample_rate: Audio sample rate in Hz.
    :type sample_rate: int
    :param n_mel: Amount of mel frequency bins, default is 128.
    :type n_mel: int, optional
    :param max_db: Maximum displayed decibel range, default is 60.0.
    :type max_db: float, optional
    :param cmap: Matplotlib colormap for the image, default is "inferno".
    :type cmap: str or Colormap, optional
    :param ax: Axes to plot on, default is `plt.gca()`.
    :type ax: Axes, optional
    """
    max_f = sample_rate // 2
    freqs = utils.mel_frequencies(n_mel, max_f)
    s_db = _db_scale(mel_spec, max_db)
    if ax is not None:
        ax.set_ylabel("Frequency [Hz]")
    return _do_create_display(
        s_db,
        hop_size,
        sample_rate,
        n_fft,
        freqs,
        cmap,
        ax,
    )


def display_figure(
    spec: NDArray[float64],
    n_fft: int,
    hop_size: int,
    sample_rate: int,
    max_db: float = 60.0,
    cmap: str | Colormap = "inferno",
    figsize: tuple[int, int] = (10, 4),
    savefile: str | None = None,
    spec_type: Literal["spec", "chroma", "mel"] = "spec",
    n_chroma: int = N_CHROMA,
    base_c: bool = True,
    n_mel: int = 128,
) -> Figure:
    """
    Create a pyplot figure with the spectrogram display and a decibel colorbar.

    Note that if `spec_type` is 'chroma' or 'mel', `spec` should be
    a chromagram or mel spectrogram, respectively.

    Returns the figure object and saves the figure if `savefile` is specified.

    :param spec: 2D spectrogram array with dimensions (time, frequency).
    :type spec: NDArray[float64]
    :param n_fft: FFT window size.
    :type n_fft: int
    :param hop_size: Number of samples between frames.
    :type hop_size: int
    :param sample_rate: Audio sample rate in Hz.
    :type sample_rate: int
    :param max_db: Maximum displayed decibel range, default is 60.0.
    :type max_db: float, optional
    :param cmap: Matplotlib colormap for the image, default is "inferno".
    :type cmap: str or Colormap, optional
    :param figsize: Figure size, default is (10, 4).
    :type figsize: tuple[int, int], optional
    :param savefile: Saved spectrogram filename, default is None (don't save).
    :type savefile: str, optional
    :param spec_type: Type of spectrogram to display
        (regular, chromagram, mel spectrogram), default is "spec" (regular).
    :type spec_type: {"spec", "chroma", "mel"}, optional
    :param n_chroma: Amount of chroma pitch bins, default is 12.
    :type n_chroma: int, optional
    :param base_c: [chromagram only] Whether to base the chroma pitch bins
        on C (True) or A (False), default is True (C).
    :type base_c: bool, optional
    :param n_mel: [mel spectrogram only] Amount of mel scale frequency bins,
        default is 128.
    :type n_mel: int, optional
    """
    fig, ax = plt.subplots(figsize=figsize, layout="constrained")
    # Passing strings for axis formatting is how librosa does it anyway, so...
    # We decided that making an entire class hierarchy
    # for spectrograms is unnecessary.
    # It'd also be hard to verify whether an
    # e.g. MelSpectrogram class actually receives
    # mel spectrogram data.
    match spec_type:
        case "spec":
            im = create_display(
                spec,
                n_fft,
                hop_size,
                sample_rate,
                max_db,
                cmap,
                ax,
            )
            fig.suptitle("Spectrogram")
            fig.colorbar(im, format="%+2.f dB")
        case "chroma":
            im = create_display_chroma(
                spec,
                n_fft,
                hop_size,
                sample_rate,
                n_chroma,
                base_c,
                cmap,
                ax,
            )
            fig.suptitle("Chromagram")
            fig.colorbar(im, label="Intensity")
        case "mel":
            im = create_display_mel(
                spec,
                n_fft,
                hop_size,
                sample_rate,
                n_mel,
                max_db,
                cmap,
                ax,
            )
            fig.suptitle("Mel Spectrogram")
            fig.colorbar(im, format="%+2.f dB")
        case _:
            raise ValueError(
                "`spec_type` must be either 'spec', 'chroma' or 'mel'."
                f"Received: '{spec_type}'",
            )
    if savefile:
        fig.savefig(savefile)
    return fig
