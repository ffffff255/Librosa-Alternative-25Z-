import numpy as np
from librosa_alternative.display import (  # type: F821
    _db_scale,
    _frames_to_samples,
    _frames_to_time,
    _samples_to_time,
)
from numpy import allclose, isclose
from pytest import warns

# pyright: reportArgumentType=false


def test_samples_to_time_scalar():
    assert isclose(_samples_to_time(1, 1000), 0.001)
    assert isclose(_samples_to_time(200, 3), 200 / 3)


def test_samples_to_time():
    assert allclose(_samples_to_time([0, 1, 2], 100), [0, 0.01, 0.02])


def test_samples_to_time_zero_sr():
    with warns(RuntimeWarning):
        _samples_to_time(1, 0)
    with warns(RuntimeWarning):
        _samples_to_time([1, 2, 3], 0)


def test_frames_to_samples_scalar():
    assert isclose(_frames_to_samples(3, 7), 21)


def test_frames_to_samples_scalar_offset():
    assert isclose(_frames_to_samples(7, 8, 4), 58)


def test_frames_to_samples():
    assert allclose(_frames_to_samples([0, 1, 2], 5), [0, 5, 10])


def test_frames_to_samples_offset():
    assert allclose(_frames_to_samples([0, 1, 2], 10, 2), [1, 11, 21])


def test_frames_to_time_scalar():
    assert isclose(_frames_to_time(3, 5, 7), 3 * 5 / 7)


def test_frames_to_time_scalar_offset():
    assert isclose(_frames_to_time(3, 5, 7, 8), (3 * 5 + 4) / 7)


def test_frames_to_time():
    assert allclose(_frames_to_time([0, 1, 2], 5, 11), [0, 5 / 11, 10 / 11])


def test_frames_to_time_offset():
    assert allclose(
        _frames_to_time([0, 1, 2], 5, 11, 16),
        [8 / 11, 13 / 11, 18 / 11],
    )


def test_db_scale():
    data = np.zeros((2, 2))
    data[0, 0] = 10**6  # ref value, 0dB
    data[0, 1] = 10**3  # -30 dB
    data[1, 0] = 10  # -50 dB
    # data[1, 1] is 0 and max_db is 50 -> clamped to -50 dB
    assert allclose(_db_scale(data, 50), np.array([[0, -30], [-50, -50]]))
