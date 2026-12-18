"""Library models (T-45; FR-25, NFR-7): every model builds, faces out and fits the reference."""

import numpy as np
import pytest

from stb_plus.core import MAX_MESH_VERTICES
from stb_plus.library import (
    LOW_SUFFIX,
    MODELS,
    PROPS_GROUP,
    STRUCTURES_GROUP,
    UV_PANEL,
    build_gantry,
    build_model,
    load_catalogue,
    to_obj,
)
from stb_plus.library.props_structures import GANTRY_CLEARANCE_M, grandstand, start_gantry
from stb_plus.library.props_track import TECPRO_BLOCK_M, hoarding, tecpro_run
from test_library_mesh import face_normals

NAMES = sorted(MODELS)


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("low", [False, True])
def test_every_model_builds_valid_meshes_on_catalogue_materials(name, low):
    model = build_model(name, low)
    catalogue = load_catalogue()
    assert model.group == MODELS[name].group + (LOW_SUFFIX if low else "")
    assert model.group in {
        PROPS_GROUP,
        STRUCTURES_GROUP,
        PROPS_GROUP + LOW_SUFFIX,
        STRUCTURES_GROUP + LOW_SUFFIX,
    }
    for mesh in model.meshes:
        material = catalogue.materials[mesh.material]
        # Signs take panel UVs (one image across the board); everything else tiles in metres.
        assert (mesh.uv_space == UV_PANEL) == (material.use == "sign")
        assert len(mesh.positions) <= MAX_MESH_VERTICES
        assert mesh.triangles.min() >= 0
        assert mesh.triangles.max() < len(mesh.positions)
        assert np.allclose(np.linalg.norm(mesh.normals, axis=1), 1.0, atol=1e-5)
        # Every triangle is wound the way its vertices' normal points.
        normals = mesh.normals[mesh.triangles[:, 0]]
        assert np.all(np.sum(face_normals(mesh) * normals, axis=1) > 0)
    lowest, _ = model.bounds()
    assert lowest[1] == pytest.approx(0.0, abs=1e-6)


@pytest.mark.parametrize("name", NAMES)
def test_low_variants_are_cheaper(name):
    assert build_model(name, low=True).triangle_count < build_model(name).triangle_count


def test_sizes_follow_the_reference():
    # TRACKSIDE.md: gantry clearance at least 4.5 m; Tecpro blocks 1.2 m high, 1 m deep.
    gantry = start_gantry()
    beam = next(m for m in gantry if m.material == "prop_paint_white")
    assert beam.positions[:, 1].min() >= GANTRY_CLEARANCE_M >= 4.5
    lowest, highest = build_model("tecpro_run").bounds()
    assert highest[1] == pytest.approx(TECPRO_BLOCK_M[1])
    assert highest[2] - lowest[2] == pytest.approx(TECPRO_BLOCK_M[2])
    marshal_low, marshal_high = build_model("marshal_post").bounds()
    assert 2.5 <= marshal_high[0] - marshal_low[0] <= 3.2


def test_gantry_columns_reach_down_to_a_lower_leg():
    for low in (False, True):
        columns = next(
            m for m in start_gantry(16.0, low, 0.8) if m.material == "prop_steel_galvanised"
        )
        assert columns.positions[:, 1].min() == pytest.approx(-0.8)
        assert build_gantry(16.0, low, 0.8).bounds()[0][1] == pytest.approx(-0.8)


def test_parameters_change_size_and_part_counts():
    run = np.vstack([m.positions for m in tecpro_run(3, low=True)])
    pitch = TECPRO_BLOCK_M[0] + 0.03
    assert run[:, 0].max() - run[:, 0].min() == pytest.approx(2 * pitch + TECPRO_BLOCK_M[0])
    assert len(tecpro_run(3)) == 2  # red and white
    stand = np.vstack([m.positions for m in grandstand(30.0, 4)])
    assert stand[:, 0].max() == pytest.approx(15.5)
    assert sum(m.triangle_count for m in hoarding(10.0)) > sum(
        m.triangle_count for m in hoarding(2.0)
    )


def test_unknown_models_are_refused_by_name():
    with pytest.raises(KeyError, match="no library model 'castle'"):
        build_model("castle")


def test_obj_export_writes_every_vertex_and_face_in_blender_axes():
    model = build_model("cone", low=True)
    text = to_obj(model)
    vertices = sum(len(m.positions) for m in model.meshes)
    assert text.count("\nv ") == vertices
    assert text.count("\nf ") == model.triangle_count
    first = model.meshes[0].positions[0]
    line = next(line for line in text.splitlines() if line.startswith("v "))
    assert [float(v) for v in line.split()[1:]] == pytest.approx(
        [first[0], -first[2], first[1]], abs=1e-4
    )
    assert model.materials[0] in text


def test_the_gantry_can_be_fitted_to_a_track_width():
    # T-57 asks for the gantry's span to fit the track: columns sit just outside it.
    for low in (False, True):
        wide = build_gantry(30.0, low)
        lo, hi = wide.bounds()
        assert wide.name == "start_gantry"
        assert wide.group == build_model("start_gantry", low).group
        assert hi[0] - lo[0] > 30.0
        assert hi[0] - lo[0] > build_model("start_gantry", low).bounds()[1][0] * 2
