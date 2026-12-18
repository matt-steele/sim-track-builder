"""Cameras and flat colours for the visual check (T-68; NFR-21)."""

import numpy as np
import pytest

from stb_plus.visual import PICTURE_SIZE, colour_for, drawn, views_for
from stb_plus.visual.views import (
    AERIAL_MARGIN,
    CHASE_BACK_M,
    EDGE_COLOURS,
    FALLBACK,
    ROLE_COLOURS,
    RUNOFF_COLOURS,
    SCATTER_COLOURS,
    SURFACE_COLOURS,
    _triple,
)


def document(points, forwards=None):
    """A document with just a centreline through kn5-space `points`."""
    forwards = forwards or [[1.0, 0.0, 0.0]] * len(points)
    s = np.r_[0, np.cumsum(np.linalg.norm(np.diff(np.array(points), axis=0), axis=1))]
    samples = [
        {"s": float(a), "p": p, "forward": f} for a, p, f in zip(s, points, forwards, strict=True)
    ]
    return {"centreline": {"samples": samples}}


def straight(length=200, step=10):
    """A straight along kn5 +x (east) at height 5."""
    return document([[float(x), 5.0, 0.0] for x in range(0, length + 1, step)])


def test_views_are_aerial_then_two_chases():
    """Aerial first (orthographic), then the chase views (perspective)."""
    views = views_for(straight())
    assert [v.name for v in views] == ["aerial", "chase_1", "chase_2"]
    assert views[0].ortho_m is not None
    assert all(v.ortho_m is None for v in views[1:])


def test_aerial_frames_the_track_from_above():
    """The aerial looks straight down on the centre and is wide enough for the track."""
    aerial = views_for(straight())[0]
    assert aerial.eye[:2] == pytest.approx((100.0, 0.0))
    assert aerial.target[:2] == pytest.approx(aerial.eye[:2])
    assert aerial.eye[2] > aerial.target[2]
    assert aerial.ortho_m == pytest.approx(200 * AERIAL_MARGIN)


def test_aerial_fits_a_deep_track_by_aspect():
    """A north-south track needs a frame its depth times the picture's aspect."""
    north = document([[0.0, 0.0, -float(z)] for z in range(0, 101, 10)])
    aspect = PICTURE_SIZE[0] / PICTURE_SIZE[1]
    assert views_for(north)[0].ortho_m == pytest.approx(100 * aspect * AERIAL_MARGIN)


def test_chase_sits_behind_and_above_looking_forward():
    """kn5 +x is Blender +x: the eye is behind (smaller x) and above, the target ahead."""
    chase = views_for(straight())[1]
    assert chase.eye[0] == pytest.approx(30.0 - CHASE_BACK_M)
    assert chase.eye[2] > 5.0
    assert chase.target[0] > chase.eye[0]


def test_kn5_south_is_blender_minus_y():
    """kn5 z points south; in Blender that is -y."""
    south = document([[0.0, 0.0, float(z)] for z in range(0, 101, 10)], [[0.0, 0.0, 1.0]] * 11)
    chase = views_for(south)[1]
    assert chase.target[1] < chase.eye[1]


@pytest.mark.parametrize(
    ("tags", "expected"),
    [
        ({"stb_role": "road"}, ROLE_COLOURS["road"]),
        ({"stb_role": "visual"}, ROLE_COLOURS["visual"]),
        ({"stb_role": "edge", "stb_material": "polish_kerb"}, EDGE_COLOURS["polish_kerb"]),
        ({"stb_role": "physics", "stb_surface": "SAND"}, SURFACE_COLOURS["SAND"]),
        ({"stb_role": "scatter", "stb_kind": "rock"}, SCATTER_COLOURS["rock"]),
        ({"stb_role": "terrain"}, ROLE_COLOURS["terrain"]),
        ({"stb_role": "horizon"}, ROLE_COLOURS["horizon"]),
        ({"stb_role": "props", "stb_group": "polish_props"}, ROLE_COLOURS["props"]),
        ({"stb_role": "runoff", "stb_surface": "GRAVEL"}, RUNOFF_COLOURS["GRAVEL"]),
        ({"stb_role": "edge", "stb_material": "unknown"}, FALLBACK),
        ({"stb_role": "mystery"}, FALLBACK),
        ({}, FALLBACK),
    ],
)
def test_colour_for(tags, expected):
    """Each role and second tag gets its colour; anything unknown is the loud fallback."""
    assert colour_for(tags) == expected


def test_drawn_hides_only_covered_physics():
    """ROAD, KERB, WALL and run-off physics are hidden; other physics and other roles are drawn."""
    assert not drawn({"stb_role": "physics", "stb_surface": "ROAD"})
    assert not drawn({"stb_role": "physics", "stb_surface": "GRAVEL"})
    assert not drawn({"stb_role": "props", "stb_material": "prop_contact_shadow"})  # T-60
    assert drawn({"stb_role": "props", "stb_material": "prop_concrete"})
    assert drawn({"stb_role": "physics", "stb_surface": "GRASS"})
    assert drawn({"stb_role": "road"})


def test_triple_is_plain_floats():
    """Numpy values come back as built-in floats."""
    out = _triple(np.array([1, 2, 3], dtype=np.float32))
    assert out == (1.0, 2.0, 3.0)
    assert all(type(v) is float for v in out)


def test_chase_views_follow_the_fractions_given():
    """T-75: the textured previews ask for more chase views than the check's two."""
    views = views_for(straight(), (0.1, 0.5, 0.9))
    assert [v.name for v in views] == ["aerial", "chase_1", "chase_2", "chase_3"]
    assert views[1].eye[0] < views[2].eye[0] < views[3].eye[0]
