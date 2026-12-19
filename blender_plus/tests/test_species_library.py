"""Tests for the species chain, blade, glb writer, library and command (STBG-14)."""

import io
import json
import struct

import numpy as np
import pytest

from species_builders import card, texture
from stb_plus.cli import EXIT_ERROR, EXIT_OK, main
from stb_plus.scatter import DEFAULT_PACK, load_regions, load_scatter_pack
from stb_plus.species import (
    AtlasSpec,
    Lod,
    Species,
    bake_atlas,
    blade_species,
    build_library,
    grass_blade,
    library_species,
    record,
    region_species,
    write_library,
)
from stb_plus.species.blade import BLADE_HALF_WIDTH_M, cylinder_normals
from stb_plus.species.gltf import GLB_MAGIC, MeshNames, glb_bytes

SMALL = AtlasSpec(grid=2, cell_px=8)
"""An atlas small enough to bake in a test."""


def plant(identifier: str = "test_tree") -> Species:
    """A species of the test card with one LOD and an impostor."""
    return Species(
        identifier, "tree", "tree", texture(), (Lod(card(), 0.0),), 100.0, 500.0, (1.0, 2.0)
    )


def test_cylinder_normals_point_away_from_the_axis() -> None:
    """The normal is the offset from the axis with its along-axis part removed."""
    normals = cylinder_normals(
        np.array([[1.0, 5.0, 0.0], [0.0, 2.0, -2.0]]),
        np.zeros((2, 3)),
        np.tile([0.0, 1.0, 0.0], (2, 1)),
    )
    assert np.allclose(normals, [[1, 0, 0], [0, 0, -1]])


def test_blade_is_double_sided_with_round_normals() -> None:
    """Both sides are present, the back's normals are the front's negated, and edges tilt apart."""
    blade = grass_blade(3)
    assert len(blade.triangles) == 12
    assert blade.normals is not None
    half = len(blade.positions) // 2
    assert np.allclose(blade.normals[half:], -blade.normals[:half])
    assert np.allclose(np.linalg.norm(blade.normals, axis=1), 1.0)
    left, right = blade.normals[0], blade.normals[4]
    assert left[0] < 0.0 < right[0]
    assert blade.positions[:, 0].max() == pytest.approx(BLADE_HALF_WIDTH_M)


def test_blade_needs_a_segment() -> None:
    """Zero segments is refused."""
    with pytest.raises(ValueError, match="at least 1"):
        grass_blade(0)


def test_glb_has_the_container_layout() -> None:
    """The file has the glTF magic, a true length field, and JSON naming the material."""
    data = glb_bytes(card(), MeshNames("m", "leaf", "test"))
    magic, version, length = struct.unpack_from("<III", data)
    json_length = struct.unpack_from("<I", data, 12)[0]
    document = json.loads(data[20 : 20 + json_length])
    assert (magic, version, length) == (GLB_MAGIC, 2, len(data))
    assert length % 4 == 0
    assert document["materials"][0]["name"] == "leaf"
    assert document["accessors"][0]["count"] == 4


def test_glb_refuses_a_mesh_without_normals() -> None:
    """The writer needs normals."""
    bare = card()
    with pytest.raises(ValueError, match="needs normals"):
        glb_bytes(type(bare)(bare.positions, bare.triangles, bare.uvs), MeshNames("m", "x", "t"))


def test_region_species_covers_each_vegetation_model_once() -> None:
    """Trees, shrubs and grass of a pack each give a species; rocks give none."""
    found = region_species(load_scatter_pack(DEFAULT_PACK), "arid")
    ids = [s.id for s in found]
    assert len(ids) == len(set(ids))
    assert {s.kind for s in found} == {"tree", "shrub", "grass"}
    assert all(s.impostor_from_m is not None and s.texture is not None for s in found)
    tree = next(s for s in found if s.kind == "tree")
    assert len(tree.lods) == 2
    assert tree.lods[1].from_m < tree.impostor_from_m


def test_blade_species_has_a_chain_and_no_impostor() -> None:
    """The blade has two strips and nothing to bake."""
    blade = blade_species()
    assert len(blade.lods) == 2
    assert blade.impostor_from_m is None
    assert blade.texture is None


def test_record_names_every_file_of_the_species() -> None:
    """The record lists the meshes, distances and the impostor's layout."""
    atlas = bake_atlas(card(), texture(), SMALL)
    entry = record(plant(), atlas)
    assert entry["meshes"] == ["meshes/test_tree_lod0.glb"]
    assert entry["impostor"]["colour"] == "impostors/test_tree.png"  # type: ignore[index]
    assert entry["impostor"]["grid"] == 2  # type: ignore[index]
    assert record(plant(), None)["impostor"] is None


def test_write_library_writes_files_and_record(tmp_path) -> None:
    """Meshes, both atlases and the record land where the record says."""
    path = write_library([plant(), blade_species()], tmp_path, SMALL)
    document = json.loads(path.read_text())
    for item in document["species"]:
        for name in item["meshes"]:
            assert (tmp_path / name).read_bytes()[:4] == b"glTF"
        if item["impostor"]:
            assert (tmp_path / item["impostor"]["normal"]).read_bytes()[:4] == b"\x89PNG"


@pytest.mark.parametrize("items", [[], [plant(), plant()]])
def test_write_library_refuses_no_species_or_repeats(tmp_path, items) -> None:
    """An empty list or a repeated id is refused."""
    with pytest.raises(ValueError, match="own id"):
        write_library(items, tmp_path, SMALL)


def test_build_library_covers_every_region_and_refuses_a_second_run(tmp_path) -> None:
    """The registry's regions all appear, with one blade, and the folder is not reused."""
    out = tmp_path / "lib"
    written = build_library(out, SMALL)
    assert [s.id for s in written] == [s.id for s in library_species(load_regions())]
    assert {"arid", "temperate"} <= {s.id.split("_")[0] for s in written}
    assert sum(s.id == "grass_blade" for s in written) == 1
    with pytest.raises(ValueError, match="already holds"):
        build_library(out, SMALL)


def test_species_command_prints_a_line_per_species_and_reports_errors(tmp_path) -> None:
    """`stb-plus species` writes the library; a bad atlas size is an error exit."""
    out = io.StringIO()
    code = main(["species", str(tmp_path / "lib"), "--grid", "2", "--cell-px", "8"], out)
    assert code == EXIT_OK
    assert "grass_blade: 2 meshes, impostor False" in out.getvalue()
    bad = io.StringIO()
    assert main(["species", str(tmp_path / "bad"), "--grid", "1"], bad) == EXIT_ERROR
