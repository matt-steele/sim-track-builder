"""The scatter in the `.stbg` handoff: species per shape variant, meshes, materials, maps."""

from __future__ import annotations

import json
import struct
from dataclasses import replace
from pathlib import Path
from types import SimpleNamespace

import jsonschema
import numpy as np
import pytest

from scatter_site import rule, settings, site
from stb_plus.core import Mesh, Node, encode_dds, load_package, open_source
from stb_plus.scatter import (
    BiomeLook,
    MapGrid,
    ScatterLook,
    Shape,
    build_scatter,
    group_name,
    load_scatter_pack,
    make_shape,
)
from stb_plus.stbg import Extras, build_handoff
from stb_plus.stbg.materials import MaterialTable
from stb_plus.stbg.scatter import (
    ScatterParts,
    look_material,
    scatter_groups,
    scatter_parts,
    shape_arrays,
    vertex_normals,
)
from stb_plus.stbg.textures import TextureFiles

ROOT = Path(__file__).resolve().parents[2]
FIXTURE = ROOT / "blender_plus/contract/fixtures/cholla_ridge"
SCHEMA = json.loads((ROOT / "docs/stbg/handoff/handoff.schema.json").read_text("utf-8"))


def _scatter():  # type: ignore[no-untyped-def]
    """The default pack placed on the shared test site."""
    return build_scatter(load_scatter_pack(), site())


def test_a_scatter_without_a_layer_adds_nothing() -> None:
    """An unplaced scatter has no instance sets."""
    pack = _scatter()
    unplaced = type(pack)(pack.pack, [], {}, pack.site, placed=False)
    assert scatter_parts(unplaced, MaterialTable(TextureFiles()), set()) == ScatterParts()


def test_each_used_variant_is_a_species_with_its_mesh_and_placements() -> None:
    """Every instance set has a placements file, a mesh that exists and a known material."""
    scatter = _scatter()
    table = MaterialTable(TextureFiles())
    parts = scatter_parts(scatter, table, set())
    assert parts.instances
    mesh_ids = {mesh["id"] for mesh in parts.meshes}
    for entry in parts.instances:
        assert set(entry["mesh_lods"]) <= mesh_ids
        assert entry["file"] in parts.files
    for mesh in parts.meshes:
        assert mesh["file"] in parts.files
        assert set(mesh["materials"].values()) <= set(table.items)
    counts = sum(entry["count"] for entry in parts.instances)
    assert counts == sum(scatter.counts.values())
    assert len(parts.meshes) == len(parts.instances)


def _grass_pack(biome: BiomeLook | None = None):  # type: ignore[no-untyped-def]
    """A stand-in pack with one grass rule, one variant, a 4 x 4 texture and `biome`."""
    config = settings(rule(variants=1))
    texture = SimpleNamespace(data=encode_dds(np.full((4, 4, 3), 90, dtype=np.uint8)))
    return SimpleNamespace(
        settings=config,
        looks={},
        style=SimpleNamespace(textures={config.rules[0].texture: texture}),
        shapes=lambda r: [make_shape(r.shape, v, 2.0) for v in range(r.variants)],
        biome_look=biome or BiomeLook(),
    )


def test_grass_maps_and_vegetation_come_with_the_instances() -> None:
    """A pack with grass gives the three maps and the manifest's vegetation block."""
    scatter = build_scatter(_grass_pack(), site())
    parts = scatter_parts(scatter, MaterialTable(TextureFiles()), set())
    assert [mesh["id"] for mesh in parts.meshes] == ["grass"]
    assert parts.meshes[0]["role"] == "vegetation"
    assert parts.vegetation is not None
    assert all(path in parts.files for path in parts.vegetation["grass"].values())


def test_the_packs_biome_look_rides_on_the_grass_entry() -> None:
    """A pack's grass look reaches `vegetation.grass.look`; its ground look is carried along."""
    biome = BiomeLook(
        grass={"density_gain": 3.0, "blade_colour": (0.8, 0.6, 0.3)}, ground={"untile": 1.0}
    )
    parts = scatter_parts(
        build_scatter(_grass_pack(biome), site()), MaterialTable(TextureFiles()), set()
    )
    assert parts.vegetation is not None
    assert parts.vegetation["grass"]["look"] == {
        "density_gain": 3.0,
        "blade_colour": [0.8, 0.6, 0.3],
    }
    assert parts.biome == biome


def test_grass_maps_are_drawn_again_on_the_terrain_grid() -> None:
    """With a terrain grid the grass maps have that grid's size, not the road box's."""
    scatter = build_scatter(_grass_pack(), site(), density_scale=0.5)
    assert scatter.density_scale == 0.5
    grid = MapGrid((-20.0, -20.0), 5.0, 6, 7)
    parts = scatter_parts(scatter, MaterialTable(TextureFiles()), set(), grid)
    assert parts.vegetation is not None
    density = parts.files[parts.vegetation["grass"]["density_map"]]
    assert struct.unpack(">II", density[16:24]) == (6, 7)


def test_shape_arrays_work_out_normals_a_shape_lacks() -> None:
    """Missing normals become unit vertex normals; the triangles are one flat array."""
    from stb_plus.scatter import make_shape  # noqa: PLC0415  why: kept with its only use

    shape = make_shape("rock", 0, 2.0)
    arrays = shape_arrays(shape)
    assert np.allclose(np.linalg.norm(arrays.normals, axis=1), 1.0, atol=1e-6)
    assert arrays.indices.ndim == 1


def test_the_handoff_carries_the_scatter_and_follows_the_schema() -> None:
    """With the scatter given, the document has instances, vegetation and their files."""
    loaded = load_package(open_source(FIXTURE / "cholla_ridge_ac.zip"))
    document = json.loads((FIXTURE / "cholla_ridge.stb-intermediate.json").read_text("utf-8"))
    models = [(m.file, m.kn5) for m in loaded.models]
    plain = build_handoff(loaded, models, document)
    extras = Extras(scatter=build_scatter(_grass_pack(), site()))
    full = build_handoff(loaded, models, document, extras)
    jsonschema.validate(full.document, SCHEMA)
    assert plain.document["instances"] == []
    assert "vegetation" not in plain.document
    assert full.document["instances"]
    assert "vegetation" in full.document
    assert len(full.document["meshes"]) > len(plain.document["meshes"])
    named = {e["file"] for e in full.document["instances"]}
    assert named <= set(full.files)
    with pytest.raises(KeyError):
        full.document["nothing"]


def test_look_material_names_the_maps_and_the_alpha_cutoff() -> None:
    """A normal-mapped alpha-tested look keeps both maps and its cutoff; a plain one has neither."""
    plain = look_material(ScatterLook("rock"))
    assert plain.samplers == {"txDiffuse": "rock.dds"}
    assert not plain.alpha_tested
    shaded = look_material(
        ScatterLook("leaf", shader="ksPerPixelAT_NM", normal="leaf_n", alpha_ref=0.4)
    )
    assert shaded.samplers == {"txDiffuse": "leaf.dds", "txNormal": "leaf_n.dds"}
    assert shaded.alpha_tested
    assert shaded.properties["ksAlphaRef"] == 0.4


def test_vertex_normals_point_up_for_a_flat_floor_and_default_up_when_degenerate() -> None:
    """A floor's normals are +y; a vertex no triangle uses gets +y rather than NaN."""
    flat = Shape(
        np.array([[0, 0, 0], [0, 0, 1], [1, 0, 0], [5, 5, 5]], dtype=float),
        np.array([[0, 1, 2]]),
        np.zeros((4, 2)),
    )
    assert vertex_normals(flat).tolist() == [[0, 1, 0]] * 4


def test_scatter_groups_name_near_and_far_groups_of_every_rule() -> None:
    """With a placed layer each rule gives its group and its far group; otherwise none."""
    scatter = build_scatter(_grass_pack(), site())
    assert scatter_groups(scatter) == frozenset({group_name("grass"), group_name("grass_lod1")})
    assert scatter_groups(None) == frozenset()
    unplaced = type(scatter)(scatter.pack, [], {}, scatter.site, placed=False)
    assert scatter_groups(unplaced) == frozenset()


def test_the_kn5s_merged_scatter_is_dropped_when_instance_sets_carry_it() -> None:
    """A scatter group under the kn5 root is exported as plain meshes only without a scatter."""
    loaded = load_package(open_source(FIXTURE / "cholla_ridge_ac.zip"))
    document = json.loads((FIXTURE / "cholla_ridge.stb-intermediate.json").read_text("utf-8"))
    model = loaded.models[0]
    vertices = np.zeros((3, 11), dtype=np.float32)
    vertices[:, 0:3] = [[0, 0, 0], [1, 0, 0], [0, 0, 1]]
    flag = Mesh(
        True, True, False, vertices, np.array([0, 1, 2]), 0, 0, 0.0, 0.0, (0, 0, 0, 1), True
    )
    group = Node(1, group_name("grass"), True, children=(Node(2, "grass_0", True, mesh=flag),))
    root = replace(model.kn5.root, children=(*model.kn5.root.children, group))
    models = [(model.file, replace(model.kn5, root=root))]
    kept = build_handoff(loaded, models, document)
    dropped = build_handoff(
        loaded, models, document, Extras(scatter=build_scatter(_grass_pack(), site()))
    )
    assert "grass_0" in {m["id"] for m in kept.document["meshes"]}
    assert "grass_0" not in {m["id"] for m in dropped.document["meshes"]}


def test_the_arid_biome_look_reaches_the_handoff_under_the_tracks_own_keys() -> None:
    """The pack's ground keys reach `lighting.ground` under the track's own and pass the schema."""
    loaded = load_package(open_source(FIXTURE / "cholla_ridge_ac.zip"))
    document = json.loads((FIXTURE / "cholla_ridge.stb-intermediate.json").read_text("utf-8"))
    document.setdefault("look", {})["ground"] = {"relief_strength": 0.2}
    models = [(m.file, m.kn5) for m in loaded.models]
    biome = load_scatter_pack().biome_look
    extras = Extras(scatter=build_scatter(_grass_pack(biome), site()))
    handoff = build_handoff(loaded, models, document, extras).document
    jsonschema.validate(handoff, SCHEMA)
    ground = handoff["lighting"]["ground"]
    assert ground["relief_strength"] == 0.2
    assert ground["untile"] == biome.ground["untile"]
    assert handoff["vegetation"]["grass"]["look"] == biome.grass_entry()
