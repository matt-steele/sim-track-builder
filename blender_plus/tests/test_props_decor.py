"""Props placed from the editor's Decor list: models, turn, size and chunk (T-273)."""

import math

import numpy as np
import pytest

from props_oval import decor, item, rows
from stb_plus.library import build_gantry, build_model
from stb_plus.props import decor_placement
from stb_plus.props.decor import (
    GANTRY_LEG_M,
    built_model,
    feet_of,
    model_name,
    nearest_s,
    prop_of,
    stretch_of,
)
from stb_plus.props.decor_footprint import DECOR_SAMPLE_M, footprint_points
from stb_plus.props.placed import UNIT_SCALE, Placement


def _box_centre(prop):
    """Plan point (x, z) the model's box centre lands on once the prop is placed."""
    low, high = built_model({"kind": prop.rule, "widthM": prop.span_m}, prop.model).bounds()
    low, high = low * prop.scale, high * prop.scale
    local = np.array([(low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0])
    c, s = math.cos(prop.yaw), math.sin(prop.yaw)
    return np.array(
        [
            prop.position[0] + local[0] * c + local[1] * s,
            prop.position[2] - local[0] * s + local[1] * c,
        ]
    )


def test_only_kinds_with_library_art_have_a_model():
    assert model_name(item("marshalPost", (0, 0), (3, 3, 3))) == "marshal_post"
    assert model_name(item("gantry", (0, 0), (20, 1, 6))) == "start_gantry"
    for kind in ("hoarding", "brakingBoard", "banner", "building", "wall", "tyreStack", "custom"):
        assert model_name(item(kind, (0, 0), (1, 1, 1))) is None


def test_the_gantry_is_built_to_the_items_width_and_others_as_the_library_has_them():
    gantry = built_model(item("gantry", (0, 0), (30, 1, 6)), "start_gantry")
    assert gantry.bounds()[1][0] - gantry.bounds()[0][0] > 30.0
    cone = built_model(item("cone", (0, 0), (1, 1, 1)), "cone")
    np.testing.assert_array_equal(cone.bounds()[1], build_model("cone").bounds()[1])
    np.testing.assert_array_equal(build_gantry(30.0).bounds()[1], gantry.bounds()[1])


def test_a_grandstand_is_stretched_to_the_item_and_small_furniture_keeps_its_size():
    low, high = build_model("grandstand").bounds()
    stand = item("grandstand", (0, 0), (40.0, 12.0, 10.0))
    sx, sy, sz = stretch_of(stand, low, high)
    assert (high[0] - low[0]) * sx == pytest.approx(40.0)
    assert (high[1] - low[1]) * sy == pytest.approx(10.0)
    assert (high[2] - low[2]) * sz == pytest.approx(12.0)
    assert stretch_of(item("cone", (0, 0), (9, 9, 9)), low, high) == UNIT_SCALE


def test_a_gantry_stands_on_two_legs_and_other_models_on_their_box():
    low, high = np.array([-5.0, 0.0, -1.0]), np.array([5.0, 6.0, 1.0])
    legs = feet_of(item("gantry", (0, 0), (10, 1, 6)), low, high)
    assert [(f.min_x, f.max_x) for f in legs] == [
        (-5.0, -5.0 + GANTRY_LEG_M),
        (5.0 - GANTRY_LEG_M, 5.0),
    ]
    box = feet_of(item("cone", (0, 0), (1, 1, 1)), low, high)
    assert [(f.min_x, f.max_x, f.min_z, f.max_z) for f in box] == [(-5.0, 5.0, -1.0, 1.0)]


@pytest.mark.parametrize("turn", [0.0, 30.0, 90.0, 200.0])
@pytest.mark.parametrize("kind", ["marshalPost", "grandstand", "gantry"])
def test_the_models_box_centre_lands_on_the_item_centre_at_the_items_heading(kind, turn):
    entry = item(kind, (12.0, -7.0), (20.0, 6.0, 8.0), turn)
    prop = prop_of(entry, model_name(entry), 0, 0.0)
    np.testing.assert_allclose(_box_centre(prop), [12.0, -7.0], atol=1e-6)
    assert prop.yaw == pytest.approx(-math.radians(turn))
    assert prop.position[1] == pytest.approx(
        0.0 - built_model(entry, prop.model).bounds()[0][1] * prop.scale[1]
    )
    assert prop.meshes == entry["meshes"] or prop.meshes == tuple(entry["meshes"])


def test_the_model_width_runs_along_the_items_width_at_every_heading():
    # Item width runs along (cos, sin) in plan (x, z); the model's +x must go there.
    entry = item("grandstand", (0.0, 0.0), (20.0, 6.0, 8.0), 90.0)
    prop = prop_of(entry, "grandstand", 0, 0.0)
    c, s = math.cos(prop.yaw), math.sin(prop.yaw)
    model_x = np.array([c, -s])  # model +x in plan (x, z), as `to_world` turns it
    along = np.array([math.cos(math.radians(90.0)), math.sin(math.radians(90.0))])
    np.testing.assert_allclose(model_x, along, atol=1e-9)


def test_a_prop_belongs_to_the_nearest_road_row():
    s, edges = rows()
    where = edges[100].mean(axis=0) + np.array([0.0, -3.0])
    assert nearest_s(where, s, edges) == s[100]
    assert nearest_s(where, np.zeros(0), np.zeros((0, 2, 2))) == 0.0


def test_the_decor_list_becomes_props_in_order_with_variants_and_counts():
    s, edges = rows()
    placement = decor_placement({"decor": decor()}, s, edges)
    assert isinstance(placement, Placement)
    assert placement.counts() == {
        "gantry": 1,
        "marshalPost": 3,
        "cone": 1,
        "lightPole": 1,
        "grandstand": 1,
    }
    assert placement.skipped == {"hoarding": 1, "building": 1}
    posts = [p for p in placement.props if p.rule == "marshalPost"]
    assert [p.variant for p in posts] == [0, 1, 2]
    gantry = placement.props[0]
    assert gantry.span_m == 20.0
    assert gantry.s == pytest.approx(200.0, abs=2.0)
    assert len(placement.occupied) > 0


def test_no_decor_places_nothing():
    s, edges = rows()
    empty = decor_placement({}, s, edges)
    assert empty.props == []
    assert empty.occupied.shape == (0, 2)


def test_footprint_points_cover_the_turned_rectangle():
    entry = item("building", (10.0, 20.0), (4.0, 2.0, 3.0), 90.0)
    points = footprint_points(entry)
    assert points.min(axis=0) == pytest.approx([9.0, 18.0])
    assert points.max(axis=0) == pytest.approx([11.0, 22.0])
    assert np.diff(np.unique(np.round(points[:, 1], 6))).max() <= DECOR_SAMPLE_M + 1e-9
