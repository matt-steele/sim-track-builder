"""Far LOD cards and the scatter placed once on its final ground (T-118, T-127)."""

from dataclasses import replace
from unittest import mock

import numpy as np

from stb_plus.build import BuildChoices, planned, prepare
from stb_plus.build.kn5_scatter import scatter_node
from stb_plus.scatter import FAR_SUFFIX, Placement, Shape, far_card, load_scatter_pack, placed
from stb_plus.scatter.place import place
from stb_plus.scatter.run import far_meshes
from stb_plus.terrain import TerrainSources
from test_build_kn5_export import _document
from test_build_scatter import _package


def _plane(angle_deg: float, height: float = 4.0) -> tuple[np.ndarray, np.ndarray]:
    """One upright quad through the origin facing `angle_deg`, with both windings."""
    a = np.radians(angle_deg)
    side = np.array([np.cos(a), 0.0, np.sin(a)])
    up = np.array([0.0, height, 0.0])
    corners = np.array([-side, side, side + up, up - side])
    faces = np.array([[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]])
    return corners, faces


def _card(*angles: float, top: bool = False) -> Shape:
    """A card of upright planes at `angles` (and a level top plane), each its own vertices."""
    parts = [_plane(a) for a in angles]
    if top:
        level = np.array([[-1, 2, -1], [1, 2, -1], [1, 2, 1], [-1, 2, 1]], dtype=float)
        parts.append((level, np.array([[0, 1, 2], [0, 2, 3], [0, 2, 1], [0, 3, 2]])))
    positions, triangles, offset = [], [], 0
    for corners, faces in parts:
        positions.append(corners)
        triangles.append(faces + offset)
        offset += len(corners)
    points = np.concatenate(positions)
    uvs = points[:, [0, 1]] * 0.1
    return Shape(points, np.concatenate(triangles), uvs, np.tile([0.0, 0.0, 1.0], (offset, 1)))


def _placement() -> Placement:
    """Twelve trees of the default pack in two chunks."""
    rule = next(r for r in load_scatter_pack().settings.rules if r.kind == "tree")
    count = 12
    rng = np.random.default_rng(7)
    return Placement(
        rule,
        rng.uniform(-50.0, 50.0, (count, 3)),
        rng.uniform(0.0, 6.28, count),
        np.ones(count),
        np.arange(count) % rule.variants,
        np.arange(count) // 6,
    )


def test_a_far_card_keeps_the_two_upright_planes_nearest_a_right_angle():
    card = _card(0.0, 60.0, 120.0, 90.0, top=True)
    far = far_card(card)
    assert len(far.triangles) == 8
    assert len(far.positions) == 8
    # The kept planes are the 0 and 90 degree ones: their vertices, in the original order.
    expected = np.concatenate([card.positions[0:4], card.positions[12:16]])
    np.testing.assert_array_equal(far.positions, expected)
    np.testing.assert_array_equal(far.uvs, card.uvs[np.r_[0:4, 12:16]])
    assert far.normals is not None
    assert len(far.normals) == 8
    # Every far triangle is one of the near card's (renumbered), both windings kept.
    near = {tuple(map(tuple, card.positions[t])) for t in card.triangles}
    assert all(tuple(map(tuple, far.positions[t])) in near for t in far.triangles)


def test_a_shape_without_two_upright_planes_is_its_own_far_card():
    single = _card(0.0, top=True)
    assert far_card(single) is single
    rock = Shape(
        np.array([[0, 0, 0], [1, 0, 0], [0, 0, 1], [0, 1, 0]], dtype=float),
        np.array([[0, 1, 2], [0, 1, 3], [0, 3, 2], [1, 2, 3]]),
        np.zeros((4, 2)),
    )
    assert far_card(rock) is rock


def test_a_degenerate_plane_counts_as_level():
    flat = Shape(np.zeros((3, 3)), np.array([[0, 1, 2]]), np.zeros((3, 2)))
    assert far_card(flat) is flat


def test_far_meshes_stand_with_the_near_cards_and_draw_beyond_them():
    placement = _placement()
    rule = replace(placement.rule, lod_out_m=300.0, far_lod_out_m=900.0)
    near_only = replace(placement, rule=replace(rule, far_lod_out_m=0.0))
    shapes = [_card(0.0, 60.0, 120.0, top=True)] * rule.variants
    far = far_meshes(replace(placement, rule=rule), shapes)
    assert far
    assert all(m.kind == rule.kind + FAR_SUFFIX for m in far)
    assert {(m.lod_in_m, m.lod_out_m) for m in far} == {(300.0, 900.0)}
    assert sum(m.instances for m in far) == len(placement.positions)
    assert sum(len(m.triangles) for m in far) == 8 * len(placement.positions)
    node = scatter_node(far[0], 3)
    assert node.mesh is not None
    assert (node.mesh.lod_in, node.mesh.lod_out) == (300.0, 900.0)
    assert far_meshes(near_only, shapes) == []


def test_the_packs_trees_have_far_cards():
    pack = load_scatter_pack()
    trees = [r for r in pack.settings.rules if r.kind == "tree"]
    assert trees
    assert all(r.far_lod_out_m > r.lod_out_m for r in trees)


def test_prepare_can_leave_the_scatter_unplaced_for_one_placement_later(tmp_path):
    package = _package(tmp_path)
    plan = prepare(_document(), package, place_scatter=False)
    assert plan.scatter is not None
    assert not plan.scatter.placed
    assert plan.scatter.meshes == []
    assert plan.scatter.choice is not None
    done = placed(plan.scatter)
    assert done.placed
    assert done.counts["grass"] > 0
    assert placed(done) is done
    assert done.counts == prepare(_document(), package).scatter.counts


def test_planned_places_the_scatter_once_on_its_final_ground(tmp_path):
    package = _package(tmp_path)
    with mock.patch("stb_plus.scatter.run.place", wraps=place) as spy:
        plan = planned(_document(), package, BuildChoices(), TerrainSources())
    assert spy.call_count == 1
    assert plan.scatter is not None
    assert plan.scatter.placed
    assert plan.scatter.counts
    # It stands on the terrain too: instances beyond the editor's 90 m ground square,
    # each on the final ground (the site's ground, terrain included) within its sink.
    bases = np.concatenate([m.layout.positions for m in plan.scatter.meshes if m.layout])
    assert (np.abs(bases[:, [0, 2]] - 5.0).max(axis=1) > 46.0).any()
    ground = plan.scatter.site.ground.probe(bases[:, 0], bases[:, 2])
    assert ground.hit.all()
    assert np.abs(bases[:, 1] - ground.height).max() < 0.5
    with mock.patch("stb_plus.scatter.run.place") as unused:
        skipped = planned(_document(), package, BuildChoices(skip=frozenset({"scatter"})))
    assert skipped.scatter is None
    assert unused.call_count == 0


def test_a_card_with_separate_back_face_vertices_keeps_its_back_faces():
    # Each winding of each plane has its own four vertices (review of #142).
    card = _card(0.0, 90.0, 45.0)
    split = Shape(
        np.concatenate([card.positions, card.positions]),
        np.concatenate(
            [
                card.triangles[0::4],
                card.triangles[1::4],
                card.triangles[2::4] + 12,
                card.triangles[3::4] + 12,
            ]
        ),
        np.concatenate([card.uvs, card.uvs]),
    )
    far = far_card(split)
    assert len(far.triangles) == 8
    assert len(far.positions) == 16


def test_a_degenerate_first_triangle_does_not_make_a_plane_level():
    card = _card(0.0, 90.0)
    degenerate = Shape(
        np.concatenate([card.positions, [[0.0, 0.0, 0.0]]]),
        np.concatenate([[[0, 0, len(card.positions)]], card.triangles]),
        np.concatenate([card.uvs, [[0.0, 0.0]]]),
    )
    far = far_card(degenerate)
    assert far is not degenerate
    assert len(far.triangles) == 8


def test_a_one_sided_planar_shape_is_not_a_card():
    card = _card(0.0, 90.0)
    front = Shape(card.positions, card.triangles[np.r_[0:2, 4:6]], card.uvs)
    assert far_card(front) is front


def test_every_far_group_a_pack_draws_is_in_every_preset():
    # A far group the preset does not list keeps the pack's lodIn while its near group
    # takes the preset's lodOut, which could leave a band where neither draws (review of #142).
    from stb_plus.presets import load_presets  # noqa: PLC0415  why: only this test needs it
    from stb_plus.scatter import group_name, load_regions  # noqa: PLC0415

    far_groups = {
        group_name(rule.kind + FAR_SUFFIX)
        for folder, _ in load_regions().packs
        for rule in load_scatter_pack(folder).settings.rules
        if rule.far_lod_out_m > rule.lod_out_m
    }
    assert far_groups
    for preset in load_presets().presets.values():
        for group in far_groups:
            near = group.removesuffix(FAR_SUFFIX)
            assert preset.lod_in_m[group] == preset.lod_out_m[near]
            assert preset.lod_out_m[group] > preset.lod_out_m[near]
