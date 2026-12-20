"""The terrain heightfield, its maps, the EXR writer and the road surface grid (STBG-10)."""

from __future__ import annotations

import struct
import zlib
from dataclasses import replace
from typing import Any

import numpy as np
import pytest

from stb_plus.build import LineFrames
from stb_plus.stbg import ground, road_grid, terrain
from stb_plus.stbg.constants import ROAD_GRID_FILE, TERRAIN_HEIGHT_FILE
from stb_plus.stbg.exr import compress_line, exr_bytes
from stb_plus.stbg.ground import Geometry, LayeredProbe, stacked

UP = np.array([0.0, 1.0, 0.0])


def quad(x: tuple[float, float], z: tuple[float, float], y: float) -> np.ndarray:
    """Two triangles (2, 3, 3) of a level rectangle at height `y`."""
    a, b, c, d = (x[0], y, z[0]), (x[1], y, z[0]), (x[1], y, z[1]), (x[0], y, z[1])
    return np.array([[a, b, c], [a, c, d]], dtype=np.float64)


def read_exr(data: bytes) -> np.ndarray:
    """Decodes `exr_bytes` output by walking its offset table."""
    window_at = data.index(b"dataWindow\x00box2i\x00") + len(b"dataWindow\x00box2i\x00") + 4
    _, _, right, bottom = struct.unpack_from("<iiii", data, window_at)
    columns, rows = right + 1, bottom + 1
    start = len(data)
    # The offset table is the `rows` offsets before the first block; find it from the last offset.
    for guess in range(len(data) - 8 * rows):
        first = struct.unpack_from("<Q", data, guess)[0]
        if first == guess + 8 * rows and struct.unpack_from("<i", data, first)[0] == 0:
            start = guess
            break
    offsets = np.frombuffer(data, "<u8", rows, offset=start)
    out = np.zeros((rows, columns), dtype=np.float32)
    for line, offset in enumerate(offsets):
        number, size = struct.unpack_from("<ii", data, int(offset))
        assert number == line
        raw = np.frombuffer(
            zlib.decompress(data[int(offset) + 8 : int(offset) + 8 + size]), np.uint8
        )
        undone = np.cumsum(raw.astype(np.int64) - 128 + np.r_[128, np.zeros(len(raw) - 1)]) % 256
        half = len(undone) // 2
        merged = np.empty(len(undone), dtype=np.uint8)
        merged[0::2], merged[1::2] = undone[:half], undone[half:]
        out[line] = np.frombuffer(merged.tobytes(), "<f4")
    return out


def test_exr_round_trips_a_height_grid() -> None:
    """Every sample comes back as written, and the header is the OpenEXR magic."""
    heights = np.random.default_rng(1).normal(size=(5, 7)).astype(np.float32)
    data = exr_bytes(heights)
    assert data[:4] == b"v/1\x01"
    assert np.array_equal(read_exr(data), heights)


def test_exr_names_its_size_and_one_float_channel() -> None:
    """The data window holds columns and rows; the channel list has one float `Y`."""
    data = exr_bytes(np.zeros((3, 4), np.float32))
    assert b"channels\x00chlist\x00" in data
    assert b"Y\x00" + struct.pack("<i", 2) in data
    assert b"compression\x00compression\x00\x01\x00\x00\x00\x02" in data
    assert struct.pack("<iiii", 0, 0, 3, 2) in data


@pytest.mark.parametrize("bad", [np.zeros(4), np.zeros((0, 3)), np.full((2, 2), np.nan)])
def test_exr_refuses_a_bad_grid(bad: np.ndarray) -> None:
    """A grid that is not 2-D, is empty or holds a non-finite value is refused."""
    with pytest.raises(ValueError, match=r"array|finite"):
        exr_bytes(bad)


def test_compress_line_is_deflate_of_split_delta_bytes() -> None:
    """The line's even bytes then odd bytes, delta coded with a bias, deflated."""
    raw = bytes(range(8))
    split = bytes([0, 2, 4, 6, 1, 3, 5, 7])
    delta = bytes([0] + [(split[i] - split[i - 1] + 128) % 256 for i in range(1, 8)])
    assert zlib.decompress(compress_line(raw)) == delta


def test_geometry_groups_triangles_by_role() -> None:
    """Road roles feed both groups; a verge only the ground; a wall neither."""
    geometry = Geometry()
    tri = quad((0, 1), (0, 1), 0)
    geometry.add("road", "road", tri)
    geometry.add("grass", "verge", tri)
    geometry.add("wall", "wall", tri)
    assert set(geometry.ground) == {"road", "grass"}
    assert set(geometry.road) == {"road"}


def test_stacked_gives_one_array_per_surface_empty_when_missing() -> None:
    """Surfaces are returned in `order`, with a (0, 3, 3) array for one with none."""
    groups = {"a": [quad((0, 1), (0, 1), 0), quad((1, 2), (0, 1), 0)]}
    out = stacked(groups, ["b", "a"])
    assert out[0].shape == (0, 3, 3)
    assert out[1].shape == (4, 3, 3)


def test_layered_probe_takes_the_highest_surface_and_its_group() -> None:
    """Where groups overlap the higher wins; off every group is NaN and -1."""
    probe = LayeredProbe(
        [quad((0, 10), (0, 10), 1.0), np.zeros((0, 3, 3)), quad((0, 5), (0, 10), 3.0)]
    )
    height, which = probe.probe(np.array([2.0, 8.0, 50.0]), np.array([5.0, 5.0, 5.0]))
    assert height[:2].tolist() == [3.0, 1.0]
    assert which.tolist() == [2, 0, -1]
    assert np.isnan(height[2])


def test_layered_probe_works_in_blocks(monkeypatch: pytest.MonkeyPatch) -> None:
    """A small block size gives the same answer as one block."""
    probe = LayeredProbe([quad((0, 10), (0, 10), 1.0)])
    xs = np.linspace(1, 9, 20)
    whole = probe.probe(xs, xs)
    monkeypatch.setattr(ground, "PROBE_BLOCK", 3)
    assert np.array_equal(probe.probe(xs, xs)[0], whole[0])


def test_grid_over_covers_the_extent_and_none_without_ground() -> None:
    """The grid starts at the low corner and reaches past the high one; no ground, no grid."""
    grid = terrain.grid_over([quad((10, 50), (20, 100), 0)])
    assert grid is not None
    assert grid.origin == (10.0, 20.0)
    assert grid.cell_m == 4.0
    assert (grid.columns, grid.rows) == (11, 21)
    assert terrain.grid_over([np.zeros((0, 3, 3))]) is None


def test_grid_over_grows_its_cell_past_the_limit(monkeypatch: pytest.MonkeyPatch) -> None:
    """More samples than the limit make the cell larger."""
    monkeypatch.setattr(terrain, "TERRAIN_MAX_CELLS", 100)
    grid = terrain.grid_over([quad((0, 400), (0, 400), 0)])
    assert grid is not None
    assert grid.cell_m == pytest.approx(40.0)


def test_fill_gaps_grows_neighbours_in_and_floors_the_rest(monkeypatch: pytest.MonkeyPatch) -> None:
    """A hole takes its neighbours' mean; all-missing becomes zero; leftovers take the floor."""
    heights = np.full((3, 3), 2.0)
    heights[1, 1] = np.nan
    assert terrain.fill_gaps(heights)[1, 1] == 2.0
    assert (terrain.fill_gaps(np.full((2, 2), np.nan)) == 0.0).all()
    monkeypatch.setattr(terrain, "TERRAIN_FILL_PASSES", 1)
    row = np.array([[1.0, np.nan, np.nan, np.nan]])
    assert terrain.fill_gaps(row).tolist() == [[1.0, 1.0, 1.0, 1.0]]


def test_surface_classes_and_slots() -> None:
    """AC keys give their class, others generic; slots are distinct, in order, and limited."""
    assert terrain.surface_classes(["road", "grass", "odd"]) == ["asphalt", "grass", "generic"]
    assert terrain.class_slots(["grass", "asphalt", "grass"]) == ["grass", "asphalt"]
    with pytest.raises(ValueError, match="limit"):
        terrain.class_slots([str(n) for n in range(33)])


def test_material_and_colour_maps() -> None:
    """Base slot in red, nothing in green and blue, opaque alpha; colour is the class tint."""
    base = np.array([[0, 1]], dtype=np.uint8)
    maps = terrain.material_map(base)
    assert maps.shape == (1, 2, 4)
    assert maps[0, 1].tolist() == [1, 0, 0, 255]
    colours = terrain.colour_map(base, ["grass", "mystery"])
    assert colours[0, 0].tolist() == [96, 120, 60]
    assert colours[0, 1].tolist() == [128, 128, 128]


def test_terrain_parts_samples_heights_and_classes() -> None:
    """A grass field with a raised asphalt strip: heights, slots, files and the manifest block."""
    geometry = Geometry()
    geometry.add("grass", "verge", quad((0, 40), (0, 40), 1.0))
    geometry.add("road", "road", quad((16, 24), (0, 40), 2.0))
    parts = terrain.terrain_parts(geometry, ["road", "grass"])
    assert parts is not None
    entry = parts.entry
    assert entry["materials"] == ["asphalt", "grass"]
    assert entry["size"] == [11, 11]
    assert entry["origin"] == [0.0, 0.0]
    assert entry["hole_map"] is None
    heights = read_exr(parts.files[TERRAIN_HEIGHT_FILE])
    assert heights[5, 5] == 2.0
    assert heights[5, 1] == 1.0
    assert set(parts.files) == {entry["height"], entry["material_map"], entry["color_map"]}
    assert terrain.terrain_parts(Geometry(), ["road"]) is None


def line(points: list[tuple[float, float, float]], closed: bool = False) -> LineFrames:
    """Frames along `points` heading +z, level."""
    count = len(points)
    s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(np.array(points), axis=0), axis=1))]
    return LineFrames(
        s,
        np.array(points),
        np.tile([0.0, 0.0, 1.0], (count, 1)),
        np.tile(UP, (count, 1)),
        np.ones(count, bool),
        "line",
        closed,
    )


def test_expected_columns_and_rows_match_the_checker() -> None:
    """A closed lap does not repeat its first column; an open one reaches its end."""
    assert road_grid.expected_columns(400.0, 100.0, closed=True) == 4
    assert road_grid.expected_columns(400.0, 100.0, closed=False) == 5
    assert road_grid.expected_columns(0.0, 100.0, closed=True) == 1
    assert road_grid.expected_rows(-8.0, 8.0, 4.0) == 5


def test_right_of_is_forward_cross_up() -> None:
    """Heading +z with +y up, the right is -x (forward x up)."""
    frames = line([(0, 0, 0), (0, 0, 10)])
    assert np.allclose(road_grid.right_of(frames), [[-1, 0, 0]] * 2)


def test_columns_at_interpolates_and_wraps() -> None:
    """Positions are interpolated at each column; a closed line wraps past its last sample."""
    frames = replace(line([(0, 0, 0), (0, 4, 10)]), s=np.array([0.0, 10.0]))
    out = road_grid.columns_at(frames, 10.0, 3, 5.0)
    assert out.position[:, 1].tolist() == [0.0, 2.0, 4.0]
    assert np.allclose(np.linalg.norm(out.forward, axis=1), 1.0)
    closed = line([(0, 0, 0), (0, 0, 5)], closed=True)
    wrapped = road_grid.columns_at(closed, 10.0, 4, 2.5)
    assert wrapped.position[3, 2] == pytest.approx(2.5)


def test_across_range_measures_from_the_nearest_sample() -> None:
    """Vertices to the right are positive t, rounded out; far ones and no ones are ignored."""
    frames = line([(0, 0, 0), (0, 0, 100)])
    vertices = np.array([[-3.2, 0, 50], [4.1, 0, 50], [900, 0, 50]])
    low, high = road_grid.across_range(frames, vertices)
    assert (low, high) == (-4.5, 3.5)
    assert road_grid.across_range(frames, np.array([[900.0, 0, 50]])) == (0.0, 0.0)


def test_road_bytes_layout() -> None:
    """Header, then f32 heights, then u8 surface ids: exactly 16 + 5n bytes."""
    data = road_grid.road_bytes(2, 3, np.arange(6.0).reshape(2, 3), np.arange(6).reshape(2, 3))
    assert data[:4] == b"STBR"
    assert struct.unpack_from("<HHII", data, 4) == (0, 1, 2, 3)
    assert len(data) == 16 + 5 * 6
    assert np.frombuffer(data, "<f4", 6, 16).tolist() == [0, 1, 2, 3, 4, 5]
    assert list(data[16 + 24 :]) == [0, 1, 2, 3, 4, 5]


def test_road_spec_entry_names_the_manifest_fields() -> None:
    """The manifest block carries the file and the grid's shape."""
    entry = road_grid.RoadSpec(4, 5, 1.0, -2.0, 0.5).entry()
    assert entry == {
        "file": ROAD_GRID_FILE,
        "columns": 4,
        "rows": 5,
        "along_spacing_m": 1.0,
        "across_min_m": -2.0,
        "across_spacing_m": 0.5,
    }


def _grid(parts: road_grid.RoadParts) -> tuple[dict[str, Any], np.ndarray, np.ndarray]:
    """The entry, heights and surfaces (columns, rows) of a road grid."""
    entry = parts.entry
    data = parts.files[ROAD_GRID_FILE]
    n = entry["columns"] * entry["rows"]
    shape = (entry["columns"], entry["rows"])
    heights = np.frombuffer(data, "<f4", n, 16).reshape(shape)
    surfaces = np.frombuffer(data, np.uint8, n, 16 + 4 * n).reshape(shape)
    return entry, heights, surfaces


def test_road_parts_reads_height_above_the_line_and_the_surface() -> None:
    """A road 2 m above the line on the right (-x) of a z-heading line, plus a kerb at 2.5 m."""
    geometry = Geometry()
    geometry.add("road", "road", quad((-4, -1), (-10, 110), 2.0))
    geometry.add("kerb", "kerb", quad((-4.5, -4), (-10, 110), 2.5))
    frames = line([(0, 0, 0), (0, 0, 100)])
    parts = road_grid.road_parts(geometry, ["road", "kerb"], frames, 100.0)
    assert parts is not None
    entry, heights, surfaces = _grid(parts)
    assert entry["columns"] == 101
    row = {
        t: round((t - entry["across_min_m"]) / entry["across_spacing_m"]) for t in (0.5, 2.0, 4.25)
    }
    assert surfaces[50, row[2.0]] == 0
    assert heights[50, row[2.0]] == pytest.approx(2.0)
    assert surfaces[50, row[4.25]] == 1
    assert heights[50, row[4.25]] == pytest.approx(2.5)
    assert surfaces[50, row[0.5]] == 255
    assert heights[50, row[0.5]] == 0.0
    assert entry["across_min_m"] <= 0.0


def test_road_parts_none_without_road_and_refuses_too_many_surfaces_or_cells(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """No road geometry gives None; 255 surfaces or too many cells raise."""
    frames = line([(0, 0, 0), (0, 0, 100)])
    assert road_grid.road_parts(Geometry(), ["road"], frames, 100.0) is None
    geometry = Geometry()
    geometry.add("road", "road", quad((-4, 0), (0, 100), 0.0))
    with pytest.raises(ValueError, match="none"):
        road_grid.road_parts(geometry, ["road", *[f"s{n}" for n in range(254)]], frames, 100.0)
    monkeypatch.setattr(road_grid, "ROAD_MAX_CELLS", 10)
    with pytest.raises(ValueError, match="cells"):
        road_grid.road_parts(geometry, ["road"], frames, 100.0)


def test_colour_map_look_varies_only_the_grass_and_is_repeatable() -> None:
    """A look patches the lawn samples, leaves the road flat and gives the same map twice."""
    from stb_plus.stbg.ground_look import GroundLook

    base = np.zeros((40, 40), dtype=np.uint8)
    base[:, :5] = 1
    look = GroundLook(seed=3, patch_amount=0.3, mottle_amount=0.2)
    first = terrain.colour_map(base, ["grass", "asphalt"], look, 4.0)
    again = terrain.colour_map(base, ["grass", "asphalt"], look, 4.0)
    assert np.array_equal(first, again)
    assert len(np.unique(first[:, 10:, 1])) > 5
    assert np.unique(first[:, :5].reshape(-1, 3), axis=0).shape[0] == 1
    flat = terrain.colour_map(base, ["grass", "asphalt"])
    assert len(np.unique(flat[:, 10:, 1])) == 1
