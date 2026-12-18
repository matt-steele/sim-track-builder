"""Every piece shape is unit sized, rests on the ground and faces outwards."""

from __future__ import annotations

import numpy as np
import pytest

from stb_plus.litter import SHAPES, piece_shape
from stb_plus.litter.shapes import icosphere


def _normals(points: np.ndarray, faces: np.ndarray) -> np.ndarray:
    """Each triangle's unnormalised normal by its winding."""
    a, b, c = points[faces[:, 0]], points[faces[:, 1]], points[faces[:, 2]]
    return np.cross(b - a, c - a)


@pytest.mark.parametrize("shape", sorted(SHAPES))
def test_each_shape_is_unit_long_and_rests_on_z_zero(shape: str) -> None:
    points, faces = piece_shape(shape, 0.4, np.random.default_rng(1))
    assert np.ptp(points[:, 0]) == pytest.approx(1.0)
    assert points[:, 2].min() == pytest.approx(0.0)
    assert np.ptp(points[:, 1]) <= 1.0 + 1e-9
    assert faces.min() == 0
    assert faces.max() == len(points) - 1


@pytest.mark.parametrize("shape", ["stone", "stick", "clump"])
def test_closed_shapes_face_outwards(shape: str) -> None:
    points, faces = piece_shape(shape, 0.5, np.random.default_rng(2))
    middle = points.mean(axis=0)
    centres = points[faces].mean(axis=1)
    outward = np.einsum("ij,ij->i", _normals(points, faces), centres - middle)
    assert (outward > 0).mean() > 0.9


def test_a_flake_faces_up() -> None:
    points, faces = piece_shape("flake", 0.5, np.random.default_rng(3))
    assert (_normals(points, faces)[:, 2] > 0).all()


def test_the_ball_subdivides_into_unit_corners() -> None:
    points, faces = icosphere(1)
    assert (len(points), len(faces)) == (42, 80)
    assert np.allclose(np.linalg.norm(points, axis=1), 1.0)
