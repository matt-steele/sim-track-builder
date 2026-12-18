"""Picture comparison (T-68; NFR-21): per-channel tolerance, bad-pixel share, diff picture."""

import numpy as np

from stb_plus.visual import Tolerance, compare_images, diff_image
from stb_plus.visual.compare import DIFF_MARK, _delta


def picture(value=100, shape=(10, 10, 3)):
    """A flat uint8 picture."""
    return np.full(shape, value, np.uint8)


def test_identical_pictures_pass():
    """No difference: no bad pixels and a pass."""
    result = compare_images(picture(), picture(), Tolerance())
    assert result.passed
    assert result.bad_pixels == 0
    assert result.max_delta == 0
    assert "0.0000% bad pixels" in result.summary()


def test_small_drift_within_channel_tolerance_passes():
    """Every pixel off by the tolerance itself still counts as the same colour."""
    result = compare_images(picture(108), picture(100), Tolerance(channel=8))
    assert result.passed
    assert result.max_delta == 8


def test_bad_share_limit_decides():
    """One bad pixel of 100 passes at 1% allowed and fails at 0.5%."""
    actual = picture()
    actual[3, 4] = (255, 100, 100)
    assert compare_images(actual, picture(), Tolerance(8, 0.01)).passed
    failed = compare_images(actual, picture(), Tolerance(8, 0.005))
    assert not failed.passed
    assert failed.bad_pixels == 1
    assert failed.bad_share == 0.01


def test_size_mismatch_fails():
    """Pictures of different sizes never pass, whatever the tolerance."""
    result = compare_images(picture(shape=(10, 12, 3)), picture(), Tolerance(255, 1.0))
    assert not result.passed
    assert result.bad_share == 1.0
    assert result.summary() == "size differs from the golden"


def test_alpha_is_ignored():
    """An RGBA picture compares by RGB only."""
    actual = picture(shape=(4, 4, 4))
    actual[..., 3] = 0
    assert compare_images(actual, picture(shape=(4, 4, 3)), Tolerance(0, 0.0)).passed


def test_diff_image_marks_bad_pixels_over_dimmed_golden():
    """Bad pixels are magenta; the rest is the golden at reduced brightness."""
    actual = picture()
    actual[0, 0] = (0, 0, 0)
    out = diff_image(actual, picture(), Tolerance())
    assert tuple(out[0, 0]) == DIFF_MARK
    assert out[5, 5, 0] < 100


def test_diff_image_of_different_sizes_is_the_actual():
    """Without a common size the diff is just the actual picture, RGB."""
    actual = picture(7, shape=(3, 5, 4))
    out = diff_image(actual, picture(), Tolerance())
    assert out.shape == (3, 5, 3)
    assert (out == 7).all()


def test_delta_has_no_uint8_wraparound():
    """10 - 250 is 240 apart, not 16 (uint8 subtraction would wrap)."""
    assert _delta(picture(10), picture(250)).max() == 240
