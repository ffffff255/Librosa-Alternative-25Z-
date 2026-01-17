from frontend.display import _samples_to_time, _frames_to_samples, _frames_to_time
from numpy import isclose, allclose


def test_samples_to_time():
    assert isclose(_samples_to_time(1, 1000), 0.001)
    assert isclose(_samples_to_time(200, 3), 200/3)

def test_frames_to_samples_no_offset():
    assert allclose(_frames_to_samples([0,1,2], 5), [0,5,10])

def test_frames_to_samples_offset():
    # offset = n_fft // 2
    # sample_id = frame_id * hop + offset
    assert allclose(_frames_to_samples([0,1,2], 10, 2), [1,11,21])