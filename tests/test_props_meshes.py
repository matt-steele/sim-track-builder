"""Placed props merged into kn5-ready meshes, and the overhead output check (T-57; FR-25, FR-13)."""

from dataclasses import replace

import numpy as np
import pytest

from props_oval import document as oval_document
from props_oval import oval_site, rows
from stb_plus.library import LOW_SUFFIX, PROPS_GROUP, STRUCTURES_GROUP, build_model
from stb_plus.props import (
    PlacedProp,
    UvLayout,
    build_props,
    footprints,
    merge_props,
    props_problems,
)
from stb_plus.props.check import inside_boards, surface_points
from stb_plus.props.fit import Footprint
from stb_plus.props.meshes import batches, in_cell, joined, placed_mesh, variants


def oval_props():
    s, edges = rows()
    return build_props(oval_document(), s, edges, oval_site())


def test_build_props_places_merges_and_passes_its_check():
    built = oval_props()
    assert built.placement.counts()["marshal_post"] == 6
    groups = {m.group for m in built.meshes}
    assert groups == {
        PROPS_GROUP,
        PROPS_GROUP + LOW_SUFFIX,
        STRUCTURES_GROUP,
        STRUCTURES_GROUP + LOW_SUFFIX,
    }
    assert len({m.name for m in built.meshes}) == len(built.meshes)
    assert built.problems() == []
    assert all(m.material in built.catalogue.materials for m in built.meshes)


def test_footprints_are_the_models_plan_bounds():
    found = footprints()
    post = found["marshal_post"]
    low, high = build_model("marshal_post").bounds()
    assert (post.min_x, post.max_z) == (pytest.approx(low[0]), pytest.approx(high[2]))
    assert found["grandstand"].max_z > 5.0  # rows rise backwards, away from the road


def test_a_placed_mesh_turns_like_the_footprint_and_tiles_its_uvs():
    mesh = build_model("cone").meshes[0]
    prop = PlacedProp("cone", "cone", np.array([10.0, 2.0, 5.0]), np.pi / 2, 0.0)
    moved = placed_mesh(mesh, prop, UvLayout(lambda _: 2.0))
    # Model +z goes to world +x at yaw pi/2; heights only shift.
    top = mesh.positions[:, 1].argmax()
    assert moved.positions[top, 1] == pytest.approx(mesh.positions[top, 1] + 2.0)
    ahead = np.array([[0.0, 0.0, 1.0]])
    c, s = np.cos(prop.yaw), np.sin(prop.yaw)
    turned = ahead @ np.array([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]])
    np.testing.assert_allclose(turned, [[1.0, 0.0, 0.0]], atol=1e-12)
    if mesh.uv_space == "metres":
        np.testing.assert_allclose(moved.uvs, mesh.uvs / 2.0)


def test_merging_keys_by_group_chunk_and_material_and_builds_the_gantry_to_span():
    props = [
        PlacedProp("marshal_post", "marshal_post", np.zeros(3), 0.0, 10.0),
        PlacedProp("marshal_post", "marshal_post", np.array([5.0, 0.0, 0.0]), 0.0, 20.0),
        PlacedProp("marshal_post", "marshal_post", np.zeros(3), 0.0, 900.0),
        PlacedProp("start_gantry", "start_gantry", np.zeros(3), 0.0, 0.0, 30.0),
    ]
    meshes = merge_props(props, 400.0, UvLayout(lambda _: 1.0))
    names = [m.name for m in meshes]
    assert "polish_props_00_prop_concrete" in names
    assert "polish_props_02_prop_concrete" in names
    first = next(m for m in meshes if m.name == "polish_props_00_prop_concrete")
    one = next(m for m in build_model("marshal_post").meshes if m.material == "prop_concrete")
    assert len(first.positions) == 2 * len(one.positions)
    assert first.triangles.max() == len(first.positions) - 1
    steel = [
        m for m in meshes if m.group == STRUCTURES_GROUP and m.material == "prop_steel_galvanised"
    ]
    assert np.ptp(steel[0].positions[:, 0]) > 30.0
    cache = {}
    assert len(variants(props[0], cache)) == 2
    assert len(cache) == 2


def test_big_merges_split_between_meshes():
    mesh = build_model("cone").meshes[0]
    runs = batches([mesh, mesh, mesh], limit=2 * len(mesh.positions))
    assert [len(r) for r in runs] == [2, 1]
    assert [len(r) for r in batches([mesh], limit=1)] == [1]
    merged = joined("x", "g", mesh.material, [mesh, mesh])
    assert merged.triangles.min() == 0
    props = [PlacedProp("cone", "cone", np.zeros(3), 0.0, 0.0)] * 400
    split = merge_props(props, 400.0, UvLayout(lambda _: 1.0))
    assert any(m.name.endswith("_1") for m in split)
    assert max(len(m.positions) for m in split) <= 0xFFFF


def test_the_check_fails_props_low_over_keep_out_but_not_high_ones():
    site = oval_site()
    cone = build_model("cone").meshes[0]
    on_road = PlacedProp("cone", "cone", np.array([100.0, 0.0, -100.0]), 0.0, 0.0)
    high = PlacedProp("cone", "cone", np.array([100.0, 5.0, -100.0]), 0.0, 0.0)
    clear = PlacedProp("cone", "cone", np.array([100.0, 0.0, -150.0]), 0.0, 0.0)
    meshes = [
        joined(n, "g", "m", [placed_mesh(cone, p, UvLayout(lambda _: 1.0))])
        for n, p in (("road", on_road), ("high", high), ("clear", clear))
    ]
    problems = props_problems(meshes, site.keepout, 4.5)
    assert len(problems) == 1
    assert problems[0].startswith("props mesh road:")
    big = joined("big", "g", "m", [cone] * (0xFFFF // len(cone.positions) + 1))
    assert "vertices" in props_problems([big], site.keepout, 4.5)[-1]
    assert len(surface_points(meshes[0])) == len(cone.positions) + 4 * len(cone.triangles)


def test_panel_uvs_go_into_the_props_atlas_cell_and_wrap():
    # T-61: a marshal post shows its own number, a hoarding its own design.
    uvs = np.array([[0.0, 0.0], [1.0, 1.0]])
    assert in_cell(uvs, (1, 1), 5) is uvs
    cell = in_cell(uvs, (4, 8), 5)  # column 1, row 1
    assert cell[0] == pytest.approx([(1 + 0.01) / 4, (1 + 0.01) / 8])
    assert cell[1] == pytest.approx([(2 - 0.01) / 4, (2 - 0.01) / 8])
    np.testing.assert_allclose(in_cell(uvs, (4, 8), 37), cell)
    sign = next(m for m in build_model("marshal_post").meshes if m.uv_space == "panel")
    prop = PlacedProp("marshal_post", "marshal_post", np.zeros(3), 0.0, 0.0, variant=2)
    moved = placed_mesh(sign, prop, UvLayout(lambda _: 1.0, lambda _: (4, 8)))
    assert moved.uvs[:, 0].min() > 0.5
    assert moved.uvs[:, 0].max() < 0.75
    assert moved.uvs[:, 1].max() < 1 / 8


def test_only_a_board_may_stand_low_over_run_off():
    # T-107: run-off is keep-out, but boards (and only they) may stand on it.
    full, verge = oval_site().keepout, oval_site(verge=True).keepout
    cone = build_model("cone").meshes[0]
    board = build_model("distance_board_100").meshes[0]
    on_runoff = np.array([200.0, 0.0, -110.0])
    pieces = [
        ("cone", PlacedProp("cone", "cone", np.array([250.0, 0.0, -110.0]), 0.0, 0.0), cone),
        ("board", PlacedProp("braking_board", "distance_board_100", on_runoff, 0.0, 0.0), board),
        (
            "road",
            PlacedProp("braking_board", "distance_board_100", np.array([200.0, 0, -100]), 0.0, 0.0),
            board,
        ),
    ]
    props = [replace(p, feet=(Footprint(-0.9, 0.9, -0.25, 0.25),)) for _, p, _ in pieces]
    layout = UvLayout(lambda _: 1.0)
    meshes = [
        joined(n, "g", "m", [placed_mesh(m, p, layout)])
        for (n, _, m), p in zip(pieces, props, strict=True)
    ]
    problems = props_problems(meshes, full, 4.5, (verge, props))
    assert [p.split(":")[0] for p in problems] == ["props mesh cone", "props mesh road"]
    assert inside_boards(
        np.array([[200.0, 0.5, -110.0], [210.0, 0.5, -110.0]]), props
    ).tolist() == [True, False]


def _near_sign_plane(model, sign):
    """Host triangle centroids within 1 cm of a sign triangle's plane, over its extent."""
    found = []
    for corners in sign.positions[sign.triangles]:
        low, high = corners.min(axis=0), corners.max(axis=0)
        for mesh in model.meshes:
            if mesh.uv_space == "panel":
                continue
            tri = mesh.positions[mesh.triangles].mean(axis=1)
            facing = mesh.normals[mesh.triangles[:, 0]][:, 2] < -0.5
            close = np.abs(tri[:, 2] - low[2]) < 0.01
            over = (tri[:, :2] > low[:2] + 1e-6).all(axis=1) & (tri[:, :2] < high[:2] - 1e-6).all(
                axis=1
            )
            found += list(tri[close & over & facing])
    return found


@pytest.mark.parametrize("name", ["marshal_post", "hoarding", "start_gantry", "distance_board_100"])
def test_signs_have_no_host_polygon_in_their_plane(name):
    # Matt: signs flickered at distance, z-fighting the faces they sit on. Each sign
    # now replaces the host's front face, so no host triangle shares its plane.
    for low in (False, True):
        model_name = f"{name} low={low}"
        model = build_model(name, low=low)
        signs = [m for m in model.meshes if m.uv_space == "panel"]
        # Low variants keep their sign too: it must not vanish when the LOD switches.
        assert signs or "gantry" in name, model_name
        for sign in signs:
            assert _near_sign_plane(model, sign) == [], model_name
