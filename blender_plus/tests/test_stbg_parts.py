"""The `.stbg` writer's small parts: GLB, names, textures, materials and tiles."""

from __future__ import annotations

import json
import struct

import numpy as np
import pytest

from stb_plus.core import Material, Texture, encode_dds, read_png
from stb_plus.stbg import glb
from stb_plus.stbg.glb import MeshArrays
from stb_plus.stbg.materials import (
    DEFAULT_DETAIL_SCALE,
    MaterialTable,
    is_placeholder,
    material_class,
    material_intent,
    material_params,
)
from stb_plus.stbg.names import safe_name, unique
from stb_plus.stbg.textures import TextureFiles, texture_png
from stb_plus.stbg.tiles import bisect_long_edges, split_mesh

TRIANGLE = np.array([[0, 0, 0], [1, 0, 0], [0, 1, 0]], dtype=np.float32)
"""One triangle's positions."""


def _dds(width: int = 16, height: int = 16, alpha: int = 255, seed: int = 0) -> bytes:
    """A small DDS texture with a constant alpha and seed-dependent colour."""
    pixels = np.full((height, width, 4), alpha, dtype=np.uint8)
    pixels[..., 0] = seed
    return encode_dds(pixels, "BC3")


def _texture(name: str = "road.dds", **kwargs: int) -> Texture:
    """A kn5 texture holding a small DDS."""
    return Texture(1, name, _dds(**kwargs))


def _material(**properties: float) -> Material:
    """A diffuse-only kn5 material with the given properties."""
    return Material("road", "ksPerPixel", 0, False, 0, dict(properties), {"txDiffuse": "road.dds"})


def _chunks(data: bytes) -> tuple[dict[str, object], bytes]:
    """The JSON document and binary chunk of a GLB, after checking its header."""
    magic, version, total = struct.unpack_from("<III", data)
    assert (magic, version, total) == (glb.MAGIC, 2, len(data))
    size, kind = struct.unpack_from("<II", data, 12)
    assert kind == glb.CHUNK_JSON
    document = json.loads(data[20 : 20 + size])
    offset = 20 + size
    binary_size, binary_kind = struct.unpack_from("<II", data, offset)
    assert binary_kind == glb.CHUNK_BIN
    return document, data[offset + 8 : offset + 8 + binary_size]


def test_glb_round_trips_a_triangle() -> None:
    """The document names the material and the binary holds the arrays as written."""
    normals = np.tile([0.0, 0.0, 1.0], (3, 1))
    uvs = np.array([[0, 0], [1, 0], [0, 1]], dtype=np.float32)
    data = glb.glb_bytes(MeshArrays(TRIANGLE, normals, uvs, np.array([0, 1, 2])), "tarmac")
    document, binary = _chunks(data)
    assert len(data) % 4 == 0
    assert document["materials"] == [{"name": "tarmac"}]
    first = document["bufferViews"][0]  # type: ignore[index]
    assert np.frombuffer(binary, "<f4", 9).reshape(3, 3).tolist() == TRIANGLE.tolist()
    assert document["accessors"][0]["max"] == [1.0, 1.0, 0.0]  # type: ignore[index]
    assert first["byteOffset"] == 0
    assert np.frombuffer(binary[-12:], "<u4").tolist() == [0, 1, 2]


def test_glb_refuses_mismatched_or_broken_input() -> None:
    """Counts must agree and indices must be whole triangles of existing vertices."""
    normals, uvs = np.zeros((3, 3)), np.zeros((3, 2))
    with pytest.raises(ValueError, match="same vertex count"):
        glb.glb_bytes(MeshArrays(TRIANGLE, normals[:2], uvs, np.array([0, 1, 2])), "m")
    with pytest.raises(ValueError, match="whole triangles"):
        glb.glb_bytes(MeshArrays(TRIANGLE, normals, uvs, np.array([0, 1])), "m")
    with pytest.raises(ValueError, match="whole triangles"):
        glb.glb_bytes(MeshArrays(TRIANGLE, normals, uvs, np.array([0, 1, 3])), "m")


def test_glb_writes_an_empty_mesh() -> None:
    """A mesh with no vertices is still a valid file (no bounds to state)."""
    empty = np.zeros((0, 3))
    data = glb.glb_bytes(
        MeshArrays(empty, empty, np.zeros((0, 2)), np.array([], dtype=np.uint32)), "m"
    )
    document, _ = _chunks(data)
    assert "min" not in document["accessors"][0]  # type: ignore[index]


def test_names_are_package_safe_and_unique() -> None:
    """Extensions drop, case and symbols are normalised, clashes are numbered."""
    assert safe_name("Road Macro.DDS") == "road_macro"
    assert safe_name("textures\\Grass (1).dds") == "grass_1"
    assert safe_name("???") == "unnamed"
    assert unique("a", {"b"}) == "a"
    assert unique("a", {"a", "a_2"}) == "a_3"


def test_texture_png_is_rgb_when_opaque_and_rgba_when_not() -> None:
    """Alpha is only kept when some pixel needs it."""
    assert read_png(texture_png(_texture())).shape == (16, 16, 3)
    assert read_png(texture_png(_texture(alpha=10))).shape == (16, 16, 4)


def test_texture_png_names_a_texture_it_cannot_decode() -> None:
    """A texture that is not a DDS fails with its name."""
    with pytest.raises(ValueError, match=r"road\.dds"):
        texture_png(Texture(1, "road.dds", b"not a dds"))


def test_texture_files_share_equal_bytes_and_rename_clashes() -> None:
    """The same picture is one file; the same name with other bytes gets a new name."""
    files = TextureFiles()
    first = files.add(_texture())
    assert files.add(_texture("copy.dds")) == first
    other = files.add(_texture(seed=9))
    assert (first, other) == ("textures/road.png", "textures/road_2.png")
    assert sorted(files.files) == [first, other]


def test_material_class_follows_the_name() -> None:
    """The first matching word wins; no word is generic."""
    assert material_class("wall_armco") == "barrier"
    assert material_class("Kerb_red") == "kerb_paint"
    assert material_class("mystery") == "generic"


def test_horizon_materials_carry_the_ground_shader_tiling() -> None:
    """A far-hill material gets the tile sizes that select the runtime's ground shader."""
    far = Material("polish_horizon", "ksPerPixel", 0, False, 0, {}, {})
    assert material_params(far)["tile_m"] > 0.0
    assert "tile_m" not in material_params(_material(ksSpecular=0.1))


def test_material_params_carry_roughness_emission_and_cutoff() -> None:
    """Roughness is 1 minus specular; emission and cutoff appear only when used."""
    assert material_params(_material(ksSpecular=0.25)) == {"roughness": 0.75}
    lit = Material("lamp", "ksPerPixel", 0, True, 0, {"ksEmissive": 2.0, "ksAlphaRef": 0.4}, {})
    assert material_params(lit) == {"roughness": 1.0, "emission": 2.0, "alpha_cutoff": 0.4}


def test_material_intent_maps_known_samplers_and_refuses_missing_textures() -> None:
    """Diffuse becomes `albedo`; an unknown texture name is an error, not a lost map."""
    files = TextureFiles()
    texture = _texture()
    intent = material_intent(_material(), {"road.dds": texture}, files, "road")
    assert intent == {
        "id": "road",
        "class": "asphalt",
        "maps": {"albedo": "textures/road.png"},
        "params": {"roughness": 1.0},
    }
    with pytest.raises(ValueError, match="missing texture"):
        material_intent(_material(), {}, files, "road")


def test_material_table_reuses_equal_intent_and_numbers_the_rest() -> None:
    """The same name and intent is one id; a different intent under that name is `_2`."""
    table = MaterialTable(TextureFiles())
    textures = {"road.dds": _texture()}
    first = table.resolve(_material(), textures)
    assert table.resolve(_material(), textures) == first == "road"
    assert table.resolve(_material(ksSpecular=0.5), textures) == "road_2"
    assert sorted(table.items) == ["road", "road_2"]


def _grid(rows: int, size: float, shift: tuple[float, float, float] = (0, 0, 0)) -> MeshArrays:
    """A flat strip of `rows` quads along X, each `size` metres, as a world mesh."""
    x = np.arange(rows + 1) * size
    world = np.array([[xi, 0.0, z] for xi in x for z in (0.0, size)])
    indices = []
    for i in range(rows):
        a = 2 * i
        indices += [a, a + 1, a + 2, a + 1, a + 3, a + 2]
    normals = np.tile([0.0, 1.0, 0.0], (len(world), 1))
    return MeshArrays(world + shift, normals, np.zeros((len(world), 2)), np.array(indices))


def test_split_mesh_keeps_a_small_mesh_whole() -> None:
    """A mesh within reach of its chunk is one tile at the centre of its bounds."""
    (tile,) = split_mesh(_grid(2, 10.0, (500.0, 3.0, 500.0)))
    assert tile.position.tolist() == [510.0, 3.0, 505.0]
    low, high = tile.bounds
    assert low.tolist() == [-10.0, 0.0, -5.0]
    assert high.tolist() == [10.0, 0.0, 5.0]


def test_split_mesh_cuts_a_long_mesh_by_chunk_square() -> None:
    """A strip over three squares gives tiles that each fit and keep every triangle."""
    mesh = _grid(300, 10.0)
    tiles = split_mesh(mesh)
    assert len(tiles) == 3
    assert sum(len(t.indices) for t in tiles) == len(mesh.indices)
    assert all(t.positions.max() <= 750.0 for t in tiles)


def test_split_mesh_gives_nothing_for_no_vertices() -> None:
    """An empty mesh has no tiles."""
    empty = np.zeros((0, 3))
    nothing = MeshArrays(empty, empty, np.zeros((0, 2)), np.array([], dtype=np.uint32))
    assert split_mesh(nothing) == []


def test_split_mesh_cuts_a_triangle_wider_than_a_chunk() -> None:
    """A skirt triangle 3 km wide is cut until every tile fits, covering its whole area."""
    big = np.array([[0.0, 0.0, 0.0], [3000.0, 0.0, 0.0], [0.0, 0.0, 3000.0]])
    normals = np.tile([0.0, 1.0, 0.0], (3, 1))
    tiles = split_mesh(MeshArrays(big, normals, np.array([[0, 0], [1, 0], [0, 1.0]]), np.arange(3)))
    area = 0.0
    for tile in tiles:
        corners = tile.positions[np.asarray(tile.indices).reshape(-1, 3)].astype(np.float64)
        area += (
            float(
                np.linalg.norm(
                    np.cross(corners[:, 1] - corners[:, 0], corners[:, 2] - corners[:, 0]), axis=1
                ).sum()
            )
            / 2
        )
        assert np.abs(tile.positions).max() <= 750.0
    assert area == pytest.approx(3000.0 * 3000.0 / 2, rel=1e-4)
    assert len(tiles) > 3


def test_bisect_long_edges_keeps_small_meshes_and_normalises_new_normals() -> None:
    """Nothing is added when every edge is short; cut vertices get unit normals and mid UVs."""
    mesh = MeshArrays(
        TRIANGLE.astype(np.float64),
        np.tile([0.0, 0.0, 1.0], (3, 1)),
        np.array([[0, 0], [1, 0], [0, 1.0]]),
        np.arange(3),
    )
    assert bisect_long_edges(mesh, 10.0) is mesh
    cut = bisect_long_edges(mesh, 0.9)
    assert len(cut.indices) > 3
    assert np.allclose(np.linalg.norm(cut.normals, axis=1), 1.0)
    assert cut.uvs.min() >= 0.0
    assert cut.uvs.max() <= 1.0


def test_is_placeholder_tells_a_tiny_helper_from_a_picture() -> None:
    """A 4x4 flat normal or mask is a placeholder; a real picture and a broken DDS are not."""
    assert is_placeholder(_texture(width=4, height=4))
    assert not is_placeholder(_texture(width=64, height=64))
    assert not is_placeholder(Texture(1, "broken.dds", b"nope"))


def test_material_intent_drops_placeholder_maps() -> None:
    """A material whose normal map is a 4x4 helper ships no normal map."""
    material = Material(
        "runoff", "ksPerPixel", 0, False, 0, {}, {"txDiffuse": "d.dds", "txNormal": "n.dds"}
    )
    textures = {"d.dds": _texture("d.dds", width=32, height=32), "n.dds": _texture("n.dds")}
    textures["n.dds"] = _texture("n.dds", width=4, height=4)
    intent = material_intent(material, textures, TextureFiles(), "runoff")
    assert list(intent["maps"]) == ["albedo"]


def test_material_params_carry_multilayer_detail_numbers() -> None:
    """A multilayer material gives its detail repeats, mix brightness and normal tiling."""
    material = _material(multR=0.1, magicMult=1.2, detailNMMult=256.0)
    assert material_params(material) == {
        "roughness": 1.0,
        "detail_scale": 0.1,
        "detail_magic": 1.2,
        "detail_normal_scale": 256.0,
    }


def test_a_detail_map_without_multr_gets_the_default_tiling_and_no_detail_normal() -> None:
    """The polished road has a detail map but no multR: it is tiled in world space by default."""
    material = Material(
        "polish_road", "ksPerPixelMultiMap", 0, False, 0, {},
        {"txDiffuse": "d.dds", "txDetail": "det.dds", "txNormalDetail": "dn.dds"},
    )  # fmt: skip
    # Different sizes, so the three pictures do not share one deduplicated file.
    textures = {
        "d.dds": _texture("d.dds", width=64, height=64),
        "det.dds": _texture("det.dds", width=32, height=32),
        "dn.dds": _texture("dn.dds", width=16, height=16),
    }
    files = TextureFiles()
    intent = material_intent(material, textures, files, "polish_road")
    assert intent["params"]["detail_scale"] == DEFAULT_DETAIL_SCALE
    assert "detail_albedo" in intent["maps"]
    assert "detail_normal" not in intent["maps"]
    # The dropped detail normal map is never written: only the two kept pictures are.
    assert sorted(files.files) == ["textures/d.png", "textures/det.png"]


def test_material_params_ignore_float32_noise_in_the_multilayer_numbers() -> None:
    """The scene's number and the kn5's 32-bit copy of it give one manifest value."""
    scene = material_params(_material(multR=0.5, magicMult=1.176471, detailNMMult=2047.999712))
    kn5 = material_params(_material(multR=0.5, magicMult=1.176471, detailNMMult=2047.999756))
    assert scene == kn5
    assert scene["detail_normal_scale"] == 2048.0
