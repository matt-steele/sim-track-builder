"""Tests for the impostor atlas layout (STBG-14)."""

import numpy as np
import pytest

from stb_plus.species import AtlasSpec, cell_direction, octahedral_direction, view_axes


def test_spec_sizes() -> None:
    """The atlas side and cell count follow the grid."""
    spec = AtlasSpec(grid=4, cell_px=32)
    assert (spec.side_px, spec.cells) == (128, 16)


@pytest.mark.parametrize(("grid", "cell_px"), [(1, 8), (4, 0)])
def test_spec_refuses_too_small(grid: int, cell_px: int) -> None:
    """A grid under 2 or an empty cell is refused."""
    with pytest.raises(ValueError, match="atlas needs"):
        AtlasSpec(grid=grid, cell_px=cell_px)


def test_octahedral_centre_is_straight_up() -> None:
    """The middle of the square is the view from above."""
    assert np.allclose(octahedral_direction(0.5, 0.5), [0.0, 1.0, 0.0])


def test_octahedral_edge_is_level() -> None:
    """The square's edge midpoints are on the horizon."""
    assert octahedral_direction(1.0, 0.5)[1] == pytest.approx(0.0, abs=1e-12)


def test_every_cell_direction_is_a_unit_vector_above_ground() -> None:
    """Each cell looks from the upper hemisphere, and no two cells share a direction."""
    spec = AtlasSpec(grid=6, cell_px=4)
    found = [cell_direction(spec, c, r) for r in range(6) for c in range(6)]
    assert all(np.linalg.norm(d) == pytest.approx(1.0) and d[1] > 0.0 for d in found)
    assert len({tuple(np.round(d, 6)) for d in found}) == 36


def test_cell_direction_refuses_outside_cells() -> None:
    """A cell outside the grid is an error."""
    with pytest.raises(ValueError, match="outside"):
        cell_direction(AtlasSpec(grid=4, cell_px=4), 4, 0)


def test_view_axes_are_orthonormal_and_upright() -> None:
    """Right and up are unit, square to the view and to each other; up leans to world up."""
    direction = np.array([0.6, 0.64, 0.48])
    right, up = view_axes(direction)
    assert np.allclose([right @ up, right @ direction, up @ direction], 0.0, atol=1e-12)
    assert np.linalg.norm(right) == pytest.approx(1.0)
    assert up[1] > 0.0


def test_view_axes_from_straight_above_use_the_x_axis() -> None:
    """Looking straight down has no horizontal, so right falls back to world x."""
    right, _ = view_axes(np.array([0.0, 1.0, 0.0]))
    assert np.allclose(right, [1.0, 0.0, 0.0])
