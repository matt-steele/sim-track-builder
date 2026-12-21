"""Scatter models as OBJ text, foliage cards and scatter looks (T-65; FR-8)."""

import numpy as np
import pytest

from stb_plus.scatter import (
    CardView,
    ModelError,
    RuleError,
    ScatterLook,
    atlas_rect,
    card_shape,
    drop_level_planes,
    fit_uvs,
    look_of,
    looks_from,
    read_obj,
    view_axes,
    write_obj,
)
from stb_plus.scatter.shapes import Shape

QUAD = """# two triangles sharing an edge, every corner listed on its own
v 0 0 0
v 1 0 0
v 1 1 0
v 0 0 0
v 1 1 0
v 0 1 0
vt 0 0
vt 1 0
vt 1 1
vt 0 1
vn 0 0 2
o ignored
f 1/1/1 2/2/1 3/3/1
f 4/1/1 5/3/1 6/4/1
"""


def test_read_obj_shares_equal_corners_and_turns_v_down():
    shape = read_obj(QUAD)
    assert len(shape.positions) == 4
    assert shape.triangles.shape == (2, 3)
    np.testing.assert_allclose(shape.normals, np.tile([0.0, 0.0, 1.0], (4, 1)))
    # OBJ's v = 0 is the image's bottom row, the kn5's v = 1.
    bottom_left = np.flatnonzero((shape.positions == [0, 0, 0]).all(axis=1))[0]
    assert shape.uvs[bottom_left].tolist() == [0.0, 1.0]


def test_write_obj_round_trips():
    shape = read_obj(QUAD)
    again = read_obj(write_obj(shape))
    np.testing.assert_allclose(again.positions[again.triangles], shape.positions[shape.triangles])
    np.testing.assert_allclose(again.uvs[again.triangles], shape.uvs[shape.triangles])
    with pytest.raises(ModelError, match="normals"):
        write_obj(Shape(shape.positions, shape.triangles, shape.uvs))


@pytest.mark.parametrize(
    ("text", "message"),
    [
        ("v 0 0 0\n", "no faces"),
        (QUAD + "f 1/1/1 2/2/1 3/3/1 4/4/1\n", "triangles"),
        (QUAD + "f 1//1 2//1 3//1\n", "position, UV and normal"),
        (QUAD + "f 1/a/1 2/2/1 3/3/1\n", "three numbers"),
        (QUAD + "f 9/1/1 2/2/1 3/3/1\n", "out of range"),
        (QUAD + "v 1 x 0\n", "3 numbers"),
    ],
)
def test_bad_obj_files_are_refused(text, message):
    with pytest.raises(ModelError, match=message):
        read_obj(text)


def test_atlas_cells_fill_rows_from_the_top_left():
    assert atlas_rect(0, 4, 2) == (0.0, 0.0, 0.25, 0.5)
    assert atlas_rect(5, 4, 2) == (0.25, 0.5, 0.5, 1.0)
    with pytest.raises(ValueError, match="outside"):
        atlas_rect(8, 4, 2)


def test_fit_uvs_leaves_a_gutter_and_refuses_tiling_uvs():
    fitted = fit_uvs(np.array([[0.0, 0.0], [1.0, 1.0]]), (0.5, 0.0, 1.0, 0.5), 0.1)
    np.testing.assert_allclose(fitted, [[0.55, 0.05], [0.95, 0.45]])
    with pytest.raises(ValueError, match=r"outside 0\.\.1"):
        fit_uvs(np.array([[1.5, 0.0]]), (0.0, 0.0, 1.0, 1.0), 0.0)


def test_view_axes_face_the_camera():
    right, toward = view_axes(0.0)
    np.testing.assert_allclose(right, [1.0, 0.0, 0.0])
    np.testing.assert_allclose(toward, [0.0, 0.0, 1.0])
    right, toward = view_axes(90.0)
    np.testing.assert_allclose(right, [0.0, 0.0, 1.0], atol=1e-12)
    np.testing.assert_allclose(toward, [-1.0, 0.0, 0.0], atol=1e-12)
    # A right-handed camera: right x up = toward the camera.
    np.testing.assert_allclose(np.cross(right, [0.0, 1.0, 0.0]), toward, atol=1e-12)


def test_cards_are_crossed_double_sided_planes_with_rounded_normals():
    views = [
        CardView(0.0, 2.0, 1.0, (0.0, 0.0, 0.5, 0.5)),
        CardView(90.0, 2.0, 1.0, (0.5, 0.0, 1.0, 0.5)),
        CardView(0.0, 2.0, 2.0, (0.0, 0.5, 0.5, 1.0), lift_m=0.6),
    ]
    shape = card_shape(views)
    assert (len(shape.positions), len(shape.triangles)) == (12, 12)
    # The first plane spans x, base at 0 and top at its height; its base shows the cell's
    # bottom row.
    first = shape.positions[:4]
    assert first[:, 0].tolist() == [-1.0, 1.0, 1.0, -1.0]
    assert first[:, 1].tolist() == [0.0, 0.0, 1.0, 1.0]
    assert shape.uvs[:4].tolist() == [[0.0, 0.5], [0.5, 0.5], [0.5, 0.0], [0.0, 0.0]]
    # The second plane turned a quarter: it spans z.
    np.testing.assert_allclose(shape.positions[4:8, 0], 0.0, atol=1e-12)
    # The top plane lies level at its lift, 2 m by 2 m.
    assert np.ptp(shape.positions[8:, 1]) == 0.0
    assert shape.positions[8, 1] == 0.6
    # Each plane is drawn both ways round over the same four corners.
    front, back = shape.triangles[0:2], shape.triangles[2:4]
    assert sorted(map(sorted, front.tolist())) == sorted(map(sorted, back.tolist()))
    # Normals are unit and lean up and out, never down.
    np.testing.assert_allclose(np.linalg.norm(shape.normals, axis=1), 1.0)
    assert (shape.normals[:, 1] > 0).all()
    with pytest.raises(ValueError, match="at least one view"):
        card_shape([])


def test_looks_read_shaders_normal_maps_and_alpha():
    manifest = {
        "scatter": {
            "looks": [
                {"texture": "rock", "shader": "ksPerPixelNM", "normal": "rockNormal"},
                {
                    "texture": "leaf",
                    "shader": "ksPerPixelAT",
                    "alphaRef": 0.4,
                    "castShadows": False,
                },
                {
                    "texture": "tree",
                    "shader": "ksPerPixelAT_NM",
                    "normal": "treeNormal",
                    "alphaRef": 0.5,
                },
            ]
        }
    }
    looks = looks_from(manifest)
    assert looks["tree"] == ScatterLook("tree", "ksPerPixelAT_NM", "treeNormal", 0.5)
    assert looks["rock"] == ScatterLook("rock", "ksPerPixelNM", "rockNormal")
    assert looks["leaf"] == ScatterLook("leaf", "ksPerPixelAT", None, 0.4, False)
    assert look_of(looks, "sand") == ScatterLook("sand")
    assert looks_from({}) == {}


@pytest.mark.parametrize(
    ("looks", "message"),
    [
        ({"a": 1}, "must be a list"),
        (["rock"], "naming its texture"),
        ([{"texture": "r", "shader": "ksFancy"}], "not one of"),
        ([{"texture": "r", "shader": "ksPerPixelNM"}], "normal map"),
        ([{"texture": "r", "shader": "ksPerPixel", "normal": "n"}], "normal map"),
        ([{"texture": "r", "shader": "ksPerPixelAT"}], "alphaRef"),
        ([{"texture": "r", "shader": "ksPerPixelAT", "alphaRef": 1.5}], "alphaRef"),
        ([{"texture": "r", "shader": "ksPerPixelAT_NM", "alphaRef": 0.5}], "normal map"),
        ([{"texture": "r", "shader": "ksPerPixelAT_NM", "normal": "n"}], "alphaRef"),
        ([{"texture": "r", "shader": "ksPerPixel", "castShadows": 1}], "castShadows"),
        ([{"texture": "r", "shader": "ksPerPixel"}] * 2, "repeat"),
    ],
)
def test_bad_looks_are_named(looks, message):
    with pytest.raises(RuleError, match=message):
        looks_from({"scatter": {"looks": looks}})


def _card_with_top() -> Shape:
    """A side plane plus a level top plane: the shape a tree card had before the fix."""
    return card_shape(
        [
            CardView(0.0, 2.0, 1.0, (0.0, 0.0, 0.5, 0.5)),
            CardView(0.0, 2.0, 2.0, (0.0, 0.5, 0.5, 1.0), lift_m=0.6),
        ]
    )


def test_drop_level_planes_keeps_only_upright_planes():
    shape = _card_with_top()
    stripped = drop_level_planes(shape)
    # one plane drawn from both sides = 4 triangles over 4 vertices
    assert len(stripped.triangles) == 4
    assert len(stripped.positions) == 4
    assert np.ptp(stripped.positions[:, 1]) == pytest.approx(1.0)


def test_drop_level_planes_keeps_arrays_in_step_and_indices_in_range():
    stripped = drop_level_planes(_card_with_top())
    assert len(stripped.uvs) == len(stripped.positions) == len(stripped.normals)
    assert stripped.triangles.min() == 0
    assert stripped.triangles.max() == len(stripped.positions) - 1


def test_drop_level_planes_returns_the_same_shape_when_nothing_is_level():
    shape = card_shape([CardView(0.0, 2.0, 1.0, (0.0, 0.0, 0.5, 0.5))])
    assert drop_level_planes(shape) is shape


def test_drop_level_planes_keeps_a_shape_without_normals():
    shape = _card_with_top()
    bare = Shape(shape.positions, shape.triangles, shape.uvs)
    assert drop_level_planes(bare).normals is None


def test_drop_level_planes_refuses_a_shape_that_is_all_level():
    shape = card_shape([CardView(0.0, 2.0, 2.0, (0.0, 0.5, 0.5, 1.0), lift_m=0.6)])
    with pytest.raises(ValueError, match="level"):
        drop_level_planes(shape)
