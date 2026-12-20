"""The placement layer: one source for the kn5 meshes and the `.stbg` handoff (STBG-6, FR-4)."""

import struct
from types import SimpleNamespace

import numpy as np
import pytest

from scatter_site import rule, settings, site
from stb_plus.core import read_png
from stb_plus.scatter import (
    MapGrid,
    build_grass_maps,
    build_scatter,
    grass_rules,
    handoff_parts,
    kn5_meshes,
    layer_of,
    make_shape,
    place,
    stbp_bytes,
)
from stb_plus.scatter.grass_maps import DRY_RGB, LUSH_RGB, clear_of_keepout, grid_for
from stb_plus.scatter.handoff import file_stem, grass_files, instance_entry
from stb_plus.scatter.layer import TRANSFORM_FLOATS


def _pack(*rules):
    """A stand-in pack: the settings and each rule's procedural shapes."""
    config = settings(*rules)
    return SimpleNamespace(
        settings=config,
        shapes=lambda r: [make_shape(r.shape, v, 2.0) for v in range(r.variants)],
    )


def _layer(*rules, grass=None):
    return layer_of(place(settings(*rules), site()), grass)


def test_transforms_put_a_shape_where_the_merged_mesh_does():
    """A shape's point through the 3x4 matrix lands on the kn5 mesh's vertex."""
    build = build_scatter(_pack(rule(variants=1)), site())
    mesh = build.meshes[0]
    first = build.layer.sets[0]
    chosen = np.flatnonzero(first.placement.chunk == mesh.chunk)
    matrix = first.transforms()[chosen[0]].reshape(3, 4)
    shape = make_shape("grass", 0, 2.0)
    moved = shape.positions @ matrix[:, :3].T + matrix[:, 3]
    np.testing.assert_allclose(moved, mesh.positions[: len(shape.positions)], atol=1e-9)


def test_instance_set_reports_its_kind_count_and_a_matrix_per_instance():
    instances = _layer(rule(kind="tuft")).sets[0]
    assert instances.kind == "tuft"
    assert instances.count == len(instances.placement.positions) > 0
    assert instances.transforms().shape == (instances.count, TRANSFORM_FLOATS)


def test_layer_counts_every_kind_even_an_empty_one():
    empty = rule(kind="nothing", density_per_ha=0.0001, edge_m=(2.0, 3.0))
    layer = _layer(rule(), empty)
    assert list(layer.counts) == ["grass", "nothing"]
    assert layer.counts["grass"] > 0


def test_kn5_meshes_come_from_the_layer_and_build_scatter_keeps_it():
    pack = _pack(rule())
    build = build_scatter(pack, site())
    assert [m.name for m in kn5_meshes(build.layer, pack)] == [m.name for m in build.meshes]
    assert build.counts == build.layer.counts
    assert build.layer.grass is not None


def test_grass_rules_are_the_grass_shaped_ones():
    rock = rule(kind="rock", shape="rock")
    assert [r.kind for r in grass_rules(settings(rock, rule()))] == ["grass"]


def test_clear_of_keepout_clears_cells_touching_the_road():
    centres = np.array([[-50.0, 0.0], [-50.0, 6.0], [-50.0, 30.0]])
    # The road spans z -5..5: a 4 m cell centred 6 m out reaches 4 m, so it touches it.
    assert clear_of_keepout(site(), centres, 4.0).tolist() == [0.0, 0.0, 1.0]
    assert clear_of_keepout(site(), centres, 1.0).tolist() == [0.0, 1.0, 1.0]


def test_grass_rules_include_grass_textured_models():
    clumps = rule(kind="clump", shape="model", texture="grass", models=("grass_a",))
    shrub = rule(kind="shrub", shape="model", texture="shrub", models=("shrub_a",))
    assert [r.kind for r in grass_rules(settings(clumps, shrub))] == ["clump"]


def test_grid_covers_the_edges_and_grows_its_cell_when_too_big():
    edges = np.array([[0.0, 0.0], [100.0, 40.0]])
    grid = grid_for(edges, 10.0)
    assert grid.origin == (-10.0, -10.0)
    assert grid.cell_m == 2.0
    assert (grid.columns - 1) * grid.cell_m >= 120.0
    huge = grid_for(np.array([[0.0, 0.0], [20000.0, 20000.0]]), 0.0)
    assert huge.cell_m > 2.0
    assert huge.columns * huge.rows <= (1 << 20) * 1.01


def test_map_grid_centres_run_row_by_row():
    centres = MapGrid((1.0, 2.0), 0.5, 3, 2).centres()
    assert centres.shape == (6, 2)
    np.testing.assert_allclose(centres[0], [1.0, 2.0])
    np.testing.assert_allclose(centres[2], [2.0, 2.0])
    np.testing.assert_allclose(centres[3], [1.0, 2.5])


def test_grass_maps_are_thick_inside_the_distance_band_and_bare_outside():
    maps = build_grass_maps(settings(rule()), site())
    assert maps is not None
    centres = maps.grid.centres()
    # Road edges run along z = -5 and z = +5, so the distance is to the nearer of the two lines.
    distance = np.minimum(np.abs(centres[:, 1] - 5.0), np.abs(centres[:, 1] + 5.0))
    middle = np.abs(centres[:, 0]) < 90.0
    density = maps.density.ravel()
    assert density.max() == pytest.approx(1.0)
    assert np.all(density[middle & (distance < 1.9)] == 0.0)
    clear = clear_of_keepout(site(), centres, maps.grid.cell_m) > 0
    band = middle & (distance > 2.1) & (distance < 59.9)
    assert np.all(density[band & clear] == 1.0)
    # Cells touching the road or the run-off grow no blades, though in the band.
    assert np.any(band & ~clear)
    assert np.all(density[~clear] == 0.0)
    assert np.all(density[middle & (distance > 60.1)] == 0.0)
    assert maps.height.max() == pytest.approx(1.0)
    assert maps.colour.shape == (maps.grid.rows, maps.grid.columns, 3)


def test_grass_maps_follow_land_cover_density_and_the_presets_share():
    thin = rule(classes=frozenset({1}), class_weights=((1, 0.25), (2, 1.0)))
    classes_at = lambda x, z: np.where(x < 0, 1, 2).astype(np.uint8)  # noqa: E731
    maps = build_grass_maps(settings(thin), site(classes_at))
    left, right = (
        maps.density[:, : maps.grid.columns // 3],
        maps.density[:, -maps.grid.columns // 3 :],
    )
    assert left.max() == pytest.approx(0.25)
    assert right.max() == pytest.approx(1.0)
    # Lush where the class is best, dry where it is poor.
    assert maps.colour[..., 0][maps.density == 1.0].max() == LUSH_RGB[0]
    # A quarter as good: three quarters of the way to the dry tint.
    poor = round(DRY_RGB[0] * 0.75 + LUSH_RGB[0] * 0.25)
    assert maps.colour[..., 0][maps.density == 0.25].min() == poor
    half = build_grass_maps(settings(rule()), site(), 0.5)
    assert half.density.max() == pytest.approx(0.5)


def test_grass_maps_blend_rules_by_thickness_and_use_a_given_grid():
    tall = rule(kind="tall", density_per_ha=200.0, scale=(2.0, 2.0))
    short = rule(density_per_ha=200.0, scale=(1.0, 1.0))
    grid = MapGrid((0.0, 10.0), 5.0, 4, 4)
    maps = build_grass_maps(settings(tall, short), site(), grid=grid)
    assert maps.grid is grid
    assert maps.density.max() == pytest.approx(1.0)
    assert maps.height.max() == pytest.approx(0.75)


def test_no_grass_rule_or_no_road_gives_no_maps():
    assert build_grass_maps(settings(rule(shape="rock")), site()) is None
    empty = site()
    object.__setattr__(empty, "edges", np.zeros((0, 2)))
    assert build_grass_maps(settings(), empty) is None


def test_grass_maps_in_bands_follow_the_sites_bands():
    banded = rule(in_bands=True)
    assert build_grass_maps(settings(banded), site()).density.max() == 0.0
    inside = lambda edge, distance: np.ones(len(edge), dtype=bool)  # noqa: E731
    with_bands = site()
    object.__setattr__(with_bands, "in_band", inside)
    assert build_grass_maps(settings(banded), with_bands).density.max() == 1.0


def test_stbp_bytes_have_the_spec_header_and_size():
    transforms = np.arange(24, dtype=np.float64).reshape(2, 12)
    data = stbp_bytes(transforms)
    assert data[:4] == b"STBP"
    assert struct.unpack_from("<HHII", data, 4) == (0, 1, 2, 12)
    assert len(data) == 16 + 96 * 2
    assert np.frombuffer(data, "<f8", offset=16).tolist() == transforms.ravel().tolist()


@pytest.mark.parametrize("bad", [np.zeros((2, 11)), np.zeros(12), np.full((1, 12), np.nan)])
def test_stbp_bytes_refuse_wrong_shapes_and_non_finite_numbers(bad):
    with pytest.raises(ValueError, match="transforms"):
        stbp_bytes(bad)


def test_file_stem_is_a_safe_name():
    assert file_stem("Grass Tuft/2") == "grass_tuft_2"
    assert file_stem("***") == "kind"


def test_grass_files_are_a_grey_density_and_height_and_an_rgb_colour():
    maps = build_grass_maps(settings(rule()), site())
    files = grass_files(maps)
    assert sorted(files) == [
        "maps/grass_color.png",
        "maps/grass_density.png",
        "maps/grass_height.png",
    ]
    shape = (maps.grid.rows, maps.grid.columns)
    assert np.squeeze(read_png(files["maps/grass_density.png"])).shape == shape
    assert read_png(files["maps/grass_color.png"]).shape == (*shape, 3)
    density = np.squeeze(read_png(files["maps/grass_density.png"]))
    assert density.max() == 255


def test_instance_entry_numbers_a_repeated_stem():
    instances = _layer(rule()).sets[0]
    taken: set[str] = set()
    first = instance_entry(instances, ["g_lod0"], taken)
    second = instance_entry(instances, ["g_lod0"], taken)
    assert (first["id"], second["id"]) == ("grass", "grass_2")
    assert first["file"] == "placements/grass.bin"
    assert first["count"] == instances.count


def test_handoff_parts_write_one_placements_file_per_kind_and_the_maps():
    pack = _pack(rule(), rule(kind="rock", shape="rock", density_per_ha=50.0))
    layer = build_scatter(pack, site()).layer
    parts = handoff_parts(layer, {"grass": ["g0"], "rock": ["r0", "r1"]})
    assert [e["id"] for e in parts.instances] == ["grass", "rock"]
    assert parts.instances[1]["mesh_lods"] == ["r0", "r1"]
    assert len(parts.files["placements/rock.bin"]) == 16 + 96 * layer.sets[1].count
    assert parts.vegetation == {
        "grass": {
            "density_map": "maps/grass_density.png",
            "height_map": "maps/grass_height.png",
            "color_map": "maps/grass_color.png",
        }
    }
    assert "maps/grass_color.png" in parts.files


def test_handoff_parts_skip_empty_sets_and_work_without_grass():
    empty = rule(kind="nothing", density_per_ha=0.0001, edge_m=(2.0, 3.0))
    layer = _layer(rule(shape="rock"), empty)
    parts = handoff_parts(layer, {"grass": ["g0"]})
    assert [e["species"] for e in parts.instances] == ["grass"]
    assert parts.vegetation is None


def test_handoff_parts_name_a_kind_with_no_meshes():
    with pytest.raises(KeyError, match="grass"):
        handoff_parts(_layer(rule()), {})
