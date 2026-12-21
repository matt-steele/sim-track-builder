"""Tests for stb_plus.stbg.ground_look: the lawn's macro variation."""

import numpy as np
import pytest

from stb_plus.stbg import ground_look as gl


def test_parse_look_defaults_and_values() -> None:
    assert not gl.parse_look({}).active
    look = gl.parse_look({"groundLook": {"seed": 5, "patchAmount": 0.2, "mottleM": 6}})
    assert (look.seed, look.patch_amount, look.mottle_m) == (5, 0.2, 6.0)
    assert look.active


def test_parse_look_refuses_bad_numbers() -> None:
    with pytest.raises(ValueError, match="negative"):
        gl.parse_look({"groundLook": {"patchAmount": -0.1}})
    with pytest.raises(ValueError, match="above zero"):
        gl.parse_look({"groundLook": {"patchM": 0}})


def test_lattice_value_is_repeatable_and_in_range() -> None:
    ix = np.arange(20)
    a = gl.lattice_value(ix, ix, 1)
    assert np.array_equal(a, gl.lattice_value(ix, ix, 1))
    assert a.min() >= 0.0
    assert a.max() <= 1.0
    assert not np.array_equal(a, gl.lattice_value(ix, ix, 2))


def test_value_noise_is_smooth_and_in_range() -> None:
    x = np.linspace(0, 5, 200)
    n = gl.value_noise(x, np.zeros_like(x), 1)
    assert n.min() >= 0.0
    assert n.max() <= 1.0
    assert np.abs(np.diff(n)).max() < 0.1


def test_shade_without_look_returns_the_input() -> None:
    colours = np.full((4, 4, 3), 100, dtype=np.uint8)
    assert gl.shade(colours, np.ones((4, 4), dtype=bool), 4.0, gl.GroundLook()) is colours


def test_shade_changes_only_masked_samples() -> None:
    colours = np.full((30, 30, 3), 100, dtype=np.uint8)
    mask = np.zeros((30, 30), dtype=bool)
    mask[:, 10:] = True
    out = gl.shade(colours, mask, 4.0, gl.GroundLook(patch_amount=0.4, mottle_amount=0.2))
    assert np.all(out[:, :10] == 100)
    assert len(np.unique(out[:, 10:, 0])) > 5


def test_gain_and_tint_brighten_and_recolour_only_the_masked_samples() -> None:
    """A gain and a tint change the lawn samples and leave the rest alone."""
    look = gl.parse_look({"groundLook": {"gain": 2.0, "tint": [1.0, 1.0, 0.5]}})
    colours = np.full((1, 2, 3), 50, dtype=np.uint8)
    mask = np.array([[True, False]])
    out = gl.shade(colours, mask, 1.0, look)
    assert out[0, 0].tolist() == [100, 100, 50]
    assert out[0, 1].tolist() == [50, 50, 50]
    with pytest.raises(ValueError, match="gain"):
        gl.parse_look({"groundLook": {"gain": 0}})


def test_parse_look_takes_the_biome_defaults_under_the_documents_own_keys() -> None:
    """The pack's lawn keys apply, key by key, beneath the document's `groundLook`."""
    defaults = {"seed": 13, "patchAmount": 0.35, "gain": 1.7}
    look = gl.parse_look({"groundLook": {"gain": 1.2}}, defaults)
    assert (look.seed, look.patch_amount, look.gain) == (13, 0.35, 1.2)
    assert gl.parse_look({}, defaults).gain == 1.7
