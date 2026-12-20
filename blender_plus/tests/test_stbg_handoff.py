"""The `.stbg` handoff for every fixture: meshes, materials and lap data."""

from __future__ import annotations

import itertools
import json
import struct
from dataclasses import replace
from pathlib import Path
from typing import Any

import jsonschema
import numpy as np
import pytest

from stb_plus.build import LineFrames
from stb_plus.core import Kn5, Mesh, Node, PlacedModel, load_package, open_source
from stb_plus.scatter import BiomeLook
from stb_plus.scene import SemanticTags
from stb_plus.stbg import Extras, Handoff, build_handoff, lap, surfaces, write_handoff
from stb_plus.stbg.handoff import _apply_biome_sky
from stb_plus.stbg.meshes import Placement, mesh_files, mesh_nodes, mesh_role, mesh_tags

ROOT = Path(__file__).resolve().parents[2]
FIXTURES = ROOT / "blender_plus/contract/fixtures"
SCHEMA = json.loads((ROOT / "docs/stbg/handoff/handoff.schema.json").read_text("utf-8"))
DOCUMENTED = sorted(FIXTURES.glob("*/*.stb-intermediate.json"))
"""Fixtures that ship their editor document."""
PACKAGES = sorted(FIXTURES.glob("*/*_ac.zip"))
"""Every AC package fixture."""


def _document(package: Path) -> dict[str, Any]:
    """The fixture's own document, or a small synthetic one for a package without it."""
    mine = package.with_name(package.name.replace("_ac.zip", ".stb-intermediate.json"))
    if mine.is_file():
        return json.loads(mine.read_text("utf-8"))  # type: ignore[no-any-return]
    angle = np.linspace(0, 2 * np.pi, 40, endpoint=False)
    ring = np.stack([300 * np.cos(angle), np.full(40, 5.0), 300 * np.sin(angle)], axis=1)
    return {
        "meta": {"closed": True, "lapLengthM": 1884.0, "displayName": "Synthetic"},
        "racingLine": {"positionsM": ring.ravel().tolist(), "closed": True},
        "timing": {"gates": [{"index": 0, "left": [300, 5, -6], "right": [300, 5, 6]}]},
        "grid": {"slots": [{"p": [290, 5, 0], "forward": [0, 0, 1]}]},
    }


def _built(package: Path) -> tuple[Any, Handoff]:
    """The loaded package and its handoff."""
    loaded = load_package(open_source(package))
    models = [(m.file, m.kn5) for m in loaded.models]
    return loaded, build_handoff(loaded, models, _document(package))


@pytest.mark.parametrize("package", PACKAGES, ids=lambda path: path.stem)
def test_every_fixture_gives_a_handoff_that_follows_the_schema(package: Path) -> None:
    """The document validates, and every path it names is a file of the folder."""
    _, handoff = _built(package)
    document = handoff.document
    jsonschema.validate(document, SCHEMA)
    assert document["meshes"]
    assert document["materials"]
    assert document["racing_line"]["samples"]
    named = {mesh["file"] for mesh in document["meshes"]}
    named |= {path for item in document["materials"] for path in item["maps"].values()}
    assert named <= set(handoff.files)
    assert set(handoff.files) - named <= {
        *(handoff.document["terrain"][key] for key in ("height", "material_map", "color_map")),
        handoff.document["road_surface"]["file"],
    }
    surface_ids = {item["id"] for item in document["surfaces"]}
    material_ids = {item["id"] for item in document["materials"]}
    for mesh in document["meshes"]:
        assert mesh["surface"] is None or mesh["surface"] in surface_ids
        assert set(mesh["materials"].values()) <= material_ids
        assert (mesh["collision"], mesh["render"]) != (False, False)


@pytest.mark.parametrize("package", PACKAGES, ids=lambda path: path.stem)
def test_every_mesh_file_is_a_glb_that_fits_its_bounds(package: Path) -> None:
    """Each GLB has the glTF header and its vertices lie inside the stated bounds."""
    _, handoff = _built(package)
    for mesh in handoff.document["meshes"]:
        data = handoff.files[mesh["file"]]
        assert data[:4] == b"glTF"
        assert struct.unpack_from("<I", data, 8)[0] == len(data)
        size = struct.unpack_from("<I", data, 12)[0]
        document = json.loads(data[20 : 20 + size])
        count = document["accessors"][0]["count"]
        binary = data[20 + size + 8 :]
        vertices = np.frombuffer(binary, "<f4", count * 3).reshape(-1, 3)
        assert np.allclose(vertices.min(0), mesh["bounds_min"])
        assert np.allclose(vertices.max(0), mesh["bounds_max"])


def test_a_fixtures_roles_and_surfaces_come_from_its_tags() -> None:
    """Cholla's road is `road` with collision on `road`, and its markings are decals."""
    loaded, handoff = _built(FIXTURES / "cholla_ridge/cholla_ridge_ac.zip")
    by_role: dict[str, list[dict[str, Any]]] = {}
    for mesh in handoff.document["meshes"]:
        by_role.setdefault(mesh["role"], []).append(mesh)
    physics_roads = [m for m in by_role["road"] if m["collision"]]
    assert physics_roads
    assert all(m["surface"] == "road" for m in physics_roads)
    assert all(not m["collision"] for m in by_role["decal"])
    assert {item["id"] for item in handoff.document["surfaces"]} >= {"road", "grass"}
    assert handoff.document["track"]["id"] == loaded.track_id


def test_lap_data_comes_from_the_document() -> None:
    """Gates, spawns and the line follow the document; the start line is at 0."""
    _, handoff = _built(FIXTURES / "cholla_ridge/cholla_ridge_ac.zip")
    document = handoff.document
    gates = document["timing"]["gates"]
    assert [g["kind"] for g in gates] == ["start_finish", "sector", "sector"]
    assert gates[0]["distance_m"] == 0.0
    assert 0 < gates[2]["distance_m"] < document["track"]["length_m"]
    kinds = {spawn["kind"] for spawn in document["spawns"]}
    assert kinds == {"grid", "pit", "hotlap"}
    samples = document["racing_line"]["samples"]
    assert samples[0]["distance_m"] == 0.0
    assert all(b["distance_m"] > a["distance_m"] for a, b in itertools.pairwise(samples))


def test_frames_from_the_build_replace_the_documents_level_ones() -> None:
    """Frames given to `build_handoff` are the ones written, not the document's points."""
    path = FIXTURES / "cholla_ridge/cholla_ridge_ac.zip"
    loaded = load_package(open_source(path))
    frames = LineFrames(
        np.array([0.0, 10.0]),
        np.array([[0.0, 1.0, 0.0], [10.0, 2.0, 0.0]]),
        np.array([[1.0, 0.0, 0.0]] * 2),
        np.array([[0.0, 1.0, 0.0]] * 2),
        np.array([True, True]),
        "racing line",
        True,
    )
    models = [(m.file, m.kn5) for m in loaded.models]
    handoff = build_handoff(loaded, models, _document(path), Extras(frames))
    assert [s["distance_m"] for s in handoff.document["racing_line"]["samples"]] == [0.0, 10.0]


def test_level_frames_need_a_racing_line() -> None:
    """A document with no line cannot give frames."""
    with pytest.raises(ValueError, match="no racing line"):
        lap.level_frames({"meta": {"closed": True}})


def test_level_frames_of_an_open_line_end_on_their_last_direction() -> None:
    """An open line's last sample repeats the direction of its last step."""
    points = [0, 0, 0, 10, 0, 0, 10, 0, 10]
    frames = lap.level_frames({"meta": {"closed": False}, "racingLine": {"positionsM": points}})
    assert frames.forward.tolist() == [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]]
    assert frames.s.tolist() == [0.0, 10.0, 20.0]
    assert not frames.closed


def test_racing_line_drops_samples_that_do_not_advance() -> None:
    """Repeated points would break `distances only go forward`."""
    frames = lap.level_frames(
        {"meta": {"closed": False}, "racingLine": {"positionsM": [0, 0, 0, 0, 0, 0, 5, 0, 0]}}
    )
    line = lap.racing_line(frames)
    assert [s["distance_m"] for s in line["samples"]] == [0.0, 5.0]
    assert line["spacing_m"] == 5.0


def test_lighting_defaults_when_the_document_has_no_sky() -> None:
    """A document without a sky still gets a complete lighting block."""
    assert lap.lighting({})["start_time_h"] == 12.0
    assert lap.lighting({"sky": {"timeH": 7.5, "haze": 0.5}})["fog"]["density"] == 0.0005


def test_spawns_are_empty_for_a_document_without_a_grid() -> None:
    """No grid, pit lane or hot-lap start gives no spawns."""
    assert lap.spawns({}) == []


def test_surfaces_skip_sections_without_a_key() -> None:
    """A section with no KEY is not a surface; friction never reaches 0."""
    loaded = load_package(open_source(FIXTURES / "cholla_ridge/cholla_ridge_ac.zip"))
    first = replace(loaded.surfaces[0], values={**loaded.surfaces[0].values, "FRICTION": "0"})
    nameless = replace(loaded.surfaces[1], values={})
    found = surfaces((first, nameless))
    assert [item["id"] for item in found] == ["road"]
    assert found[0]["friction"] == 0.01
    assert found[0]["is_valid_track"] is True


def _mesh_node(name: str, visible: bool = True) -> Node:
    """A one-triangle mesh node."""
    vertices = np.zeros((3, 11), dtype=np.float32)
    vertices[:, 0:3] = [[0, 0, 0], [1, 0, 0], [0, 0, 1]]
    mesh = Mesh(
        True, visible, False, vertices, np.array([0, 1, 2]), 0, 1, 0.0, 0.0, (0, 0, 0, 1), visible
    )
    return Node(2, name, True, mesh=mesh)


def test_mesh_role_uses_the_surface_or_the_labels_first_word() -> None:
    """Physics roles come from the surface key, visual ones from the label."""
    assert mesh_role(SemanticTags("physics", "_1", "KERB", 1)) == "kerb"
    assert mesh_role(SemanticTags("visual", "MARKS2")) == "decal"
    assert mesh_role(SemanticTags("visual", "tree12")) == "prop"
    assert mesh_role(SemanticTags("visual", "123")) == "prop"
    assert mesh_role(SemanticTags("physics", "x", "ODD", 1)) == "prop"


def test_mesh_tags_keep_collision_for_names_the_tags_cannot_rebuild() -> None:
    """`01ROAD1` is physics to AC, so the package must collide on it even if its tags are visual."""
    keys = ("ROAD", "GRASS")
    leading_zero = mesh_tags(_mesh_node("01ROAD1"), keys)
    assert (leading_zero.role, leading_zero.surface, leading_zero.physics_id) == (
        "physics",
        "ROAD",
        1,
    )
    assert mesh_tags(_mesh_node("1ROAD_1"), keys).label == "_1"
    assert mesh_tags(_mesh_node("MARKS1"), keys).role == "visual"


def test_mesh_nodes_report_whether_a_transform_sits_above() -> None:
    """A mesh under a moved dummy is flagged; one under an identity root is not."""
    moved = np.eye(4, dtype=np.float32)
    moved[3, 0] = 5.0
    root = Node(
        1,
        "root",
        True,
        children=(
            _mesh_node("a"),
            Node(1, "dummy", True, matrix=moved, children=(_mesh_node("b"),)),
        ),
    )
    kn5 = Kn5(5, None, (), (), root)
    assert [(n.name, ok) for n, ok in mesh_nodes(kn5)] == [("a", True), ("b", False)]


def test_mesh_files_skip_what_neither_draws_nor_collides() -> None:
    """A hidden visual mesh gives nothing; a hidden physics mesh is collision only."""
    taken: set[str] = set()
    hidden = _mesh_node("MARKS1", visible=False)
    assert (
        mesh_files(
            hidden, SemanticTags("visual", "MARKS1"), Placement(np.zeros(3), ("m", "m"), taken)
        )
        == []
    )
    physics = _mesh_node("1ROAD_1", visible=False)
    tags = SemanticTags("physics", "_1", "ROAD", 1)
    (built,) = mesh_files(physics, tags, Placement(np.array([100.0, 0, 0]), ("m", "m"), taken))
    assert built.entry["render"] is False
    assert built.entry["collision"] is True
    assert built.entry["position"] == [100.5, 0.0, 0.5]
    assert taken == {"1road_1"}
    with pytest.raises(ValueError, match="no mesh"):
        mesh_files(Node(1, "x", True), tags, Placement(np.zeros(3), ("m", "m"), taken))


def test_a_rotated_model_a_moved_mesh_and_an_unknown_file_are_refused() -> None:
    """Things a handoff cannot hold stop the export with a message."""
    path = FIXTURES / "cholla_ridge/cholla_ridge_ac.zip"
    loaded = load_package(open_source(path))
    document = _document(path)
    model = loaded.models[0]
    spun = replace(
        loaded, models=(PlacedModel(model.file, model.position, (0.0, 1.0, 0.0), model.kn5),)
    )
    with pytest.raises(ValueError, match="rotation"):
        build_handoff(spun, [(model.file, model.kn5)], document)
    with pytest.raises(ValueError, match="not in the package"):
        build_handoff(loaded, [("other.kn5", model.kn5)], document)
    moved = np.eye(4, dtype=np.float32)
    moved[3, 0] = 5.0
    root = Node(
        1,
        "root",
        True,
        children=(Node(1, "d", True, matrix=moved, children=(_mesh_node("1ROAD_1"),)),),
    )
    with pytest.raises(ValueError, match="moved node"):
        build_handoff(loaded, [(model.file, replace(model.kn5, root=root))], document)


def test_write_replaces_an_earlier_handoff_but_not_other_folders(tmp_path: Path) -> None:
    """Rewriting refreshes a handoff folder; a folder of something else is refused."""
    path = FIXTURES / "cholla_ridge/cholla_ridge_ac.zip"
    loaded = load_package(open_source(path))
    models = [(m.file, m.kn5) for m in loaded.models]
    handoff = build_handoff(loaded, models, _document(path))
    report = write_handoff(handoff, loaded.track_id, tmp_path)
    folder = tmp_path / report["folder"]
    (folder / "stale.txt").write_text("x")
    again = write_handoff(handoff, loaded.track_id, tmp_path)
    assert again == report
    assert not (folder / "stale.txt").exists()
    assert (folder / "handoff.json").is_file()
    assert report["textures"] > 0
    jsonschema.validate(json.loads((folder / "handoff.json").read_text("utf-8")), SCHEMA)
    (folder / "handoff.json").unlink()
    with pytest.raises(FileExistsError):
        write_handoff(handoff, loaded.track_id, tmp_path)


def _biome(post: dict[str, Any], fog: dict[str, Any]) -> Any:
    """A biome look with the given post and fog defaults."""
    return BiomeLook(post=post, fog=fog)


def test_biome_sky_fills_in_what_the_track_does_not_set() -> None:
    """The pack's post, exposure and fog colour apply to a track with no look of its own."""
    lighting: dict[str, Any] = {"exposure_ev": 0.0, "fog": {"density": 0.1, "color": [1, 1, 1]}}
    biome = _biome({"exposure_ev": -0.4, "tonemap": "agx"}, {"color": (0.9, 0.8, 0.6)})
    _apply_biome_sky(lighting, biome, {})
    assert lighting["exposure_ev"] == -0.4
    assert lighting["post"] == {"tonemap": "agx"}
    assert lighting["fog"] == {"density": 0.1, "color": [0.9, 0.8, 0.6]}


def test_the_tracks_own_look_beats_the_biome_sky() -> None:
    """A track's own look.post exposure, post keys and look.fog keys win over the pack's."""
    document = {"look": {"post": {"exposure_ev": 0.5}, "fog": {"color": [0.1, 0.1, 0.1]}}}
    lighting: dict[str, Any] = {
        "exposure_ev": 0.5,
        "post": {"tonemap": "filmic"},
        "fog": {"density": 0.1, "color": [0.1, 0.1, 0.1]},
    }
    biome = _biome({"exposure_ev": -0.4, "tonemap": "agx", "sun_energy": 1.3}, {"color": (9, 9, 9)})
    _apply_biome_sky(lighting, biome, document)
    assert lighting["exposure_ev"] == 0.5
    assert lighting["post"] == {"tonemap": "filmic", "sun_energy": 1.3}
    assert lighting["fog"]["color"] == [0.1, 0.1, 0.1]


def test_a_biome_without_sky_leaves_the_lighting_alone() -> None:
    """No pack post or fog: nothing is added."""
    lighting: dict[str, Any] = {"exposure_ev": 0.0, "fog": {"density": 0.1}}
    _apply_biome_sky(lighting, _biome({}, {}), {})
    assert lighting == {"exposure_ev": 0.0, "fog": {"density": 0.1}}
