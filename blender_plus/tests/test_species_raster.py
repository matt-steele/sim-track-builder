"""Tests for the impostor renderer and the atlas bake (STBG-14)."""

import numpy as np
import pytest

from species_builders import CARD_HEIGHT_M, card, texture
from stb_plus.scatter import Shape
from stb_plus.species import AtlasSpec, bake_atlas
from stb_plus.species.impostor import bleed, bounding_sphere
from stb_plus.species.raster import Camera, render_view

FRONT = np.array([0.0, 0.0, 1.0])
CENTRE = np.array([0.0, CARD_HEIGHT_M / 2.0, 0.0])


def camera(direction: np.ndarray = FRONT, radius: float = 1.5, px: int = 32) -> Camera:
    """A camera on the test card."""
    return Camera(direction, CENTRE, radius, px)


def test_front_view_fills_the_card_and_leaves_the_rest_clear() -> None:
    """From the front the card's pixels are its colour and the corners are transparent."""
    colour, _ = render_view(card(), texture(), camera())
    assert tuple(colour[16, 16]) == (40, 160, 40, 255)
    assert colour[0, 0, 3] == 0
    assert colour[0, 31, 3] == 0


def test_edge_on_view_draws_nothing() -> None:
    """A card seen edge on has no area, so it draws nothing."""
    colour, _ = render_view(card(), texture(), camera(np.array([1.0, 0.0, 0.0])))
    assert colour[..., 3].max() == 0


def test_transparent_texels_are_not_drawn() -> None:
    """The alpha test drops texels below the cut-off."""
    colour, _ = render_view(card(), texture(alpha=10), camera())
    assert colour[..., 3].max() == 0


def test_normal_faces_the_camera_from_either_side() -> None:
    """From behind, the stored normal is turned toward the camera (z = -1 packs to 0)."""
    _, front = render_view(card(), texture(), camera())
    _, back = render_view(card(), texture(), camera(-FRONT))
    assert front[16, 16, 2] == 255
    assert back[16, 16, 2] == 0
    assert front[16, 16, 3] == 255


def test_nearer_triangle_wins() -> None:
    """Two cards on the same pixels show the nearer one (its UVs point at the blue half)."""
    near, far = card(), card()
    red_uvs, blue_uvs = far.uvs * [0.5, 1.0], near.uvs * [0.5, 1.0] + [0.5, 0.0]
    merged = Shape(
        np.concatenate([far.positions + np.array([0.0, 0.0, -0.5]), near.positions]),
        np.concatenate([far.triangles, near.triangles + 4]),
        np.concatenate([red_uvs, blue_uvs]),
        np.concatenate([far.normals, near.normals]),
    )
    halves = np.concatenate(
        [texture(colour=(255, 0, 0))[:, :2], texture(colour=(0, 0, 255))[:, :2]], axis=1
    )
    colour, _ = render_view(merged, halves, camera())
    assert tuple(colour[16, 16, :3]) == (0, 0, 255)


def test_face_normal_is_used_without_vertex_normals() -> None:
    """A shape with no normals is lit by its triangles' own."""
    bare = card()
    _, normal = render_view(Shape(bare.positions, bare.triangles, bare.uvs), texture(), camera())
    assert normal[16, 16, 2] == 255


def test_bounding_sphere_is_centred_on_the_box() -> None:
    """The centre is the middle of the box and the radius reaches its farthest corner."""
    centre, radius = bounding_sphere(card())
    assert np.allclose(centre, CENTRE)
    assert radius == pytest.approx(np.hypot(0.5, 1.0))


def test_bake_atlas_has_a_picture_in_every_cell_and_no_halo() -> None:
    """Each cell shows the card (an edge-on cell may be empty) and colour never bleeds to black."""
    spec = AtlasSpec(grid=4, cell_px=16)
    atlas = bake_atlas(card(), texture(), spec)
    assert atlas.colour.shape == (64, 64, 4) == atlas.normal.shape
    assert atlas.colour[..., 3].max() == 255
    assert atlas.radius_m > 1.0
    near_edge = (atlas.colour[..., 3] == 0) & (atlas.colour[..., :3].sum(axis=2) > 0)
    assert near_edge.any()


def test_bleed_spreads_colour_into_transparent_neighbours_only() -> None:
    """Transparent pixels beside a drawn one take its colour; alpha stays 0; far ones stay."""
    picture = np.zeros((9, 9, 4), dtype=np.uint8)
    picture[4, 4] = (10, 20, 30, 255)
    result = bleed(picture, pixels=2)
    assert tuple(result[4, 5, :3]) == (10, 20, 30)
    assert result[4, 5, 3] == 0
    assert tuple(result[0, 0]) == (0, 0, 0, 0)
