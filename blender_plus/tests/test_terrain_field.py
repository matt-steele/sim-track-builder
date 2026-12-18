"""Plan grids sampled at kn5 points, and the document's heightmap sidecar (FR-18)."""

import json
from pathlib import Path

import numpy as np
import pytest

from stb_plus.terrain import FieldError, GridField, heightmap_field

CHOLLA = Path(__file__).resolve().parents[1] / "contract/fixtures/cholla_ridge"

# 3 rows (north) x 2 cols (east), origin at plan (10, 20), 5 m apart.
FIELD = GridField((10.0, 20.0), 5.0, np.array([[0.0, 1.0], [2.0, 3.0], [4.0, 5.0]]))


def test_nodes_come_back_exactly_with_north_as_minus_z():
    assert FIELD.bilinear(np.array([10.0]), np.array([-20.0]))[0] == 0.0
    assert FIELD.bilinear(np.array([15.0]), np.array([-30.0]))[0] == 5.0


def test_bilinear_is_linear_between_nodes():
    assert FIELD.bilinear(np.array([12.5]), np.array([-22.5]))[0] == pytest.approx(1.5)


def test_outside_takes_the_nearest_edge():
    assert FIELD.bilinear(np.array([-100.0]), np.array([100.0]))[0] == 0.0
    assert FIELD.nearest(np.array([100.0]), np.array([-100.0]))[0] == 5.0


def test_nearest_keeps_the_type():
    codes = GridField((0.0, 0.0), 1.0, np.array([[10, 20], [30, 40]], dtype=np.uint8))
    found = codes.nearest(np.array([0.9, 0.1]), np.array([-0.2, -0.9]))
    assert found.dtype == np.uint8
    assert list(found) == [20, 30]


def test_single_node_grid_is_constant():
    one = GridField((0.0, 0.0), 1.0, np.array([[7.0]]))
    assert one.bilinear(np.array([3.0]), np.array([4.0]))[0] == 7.0


def test_cholla_heightmap_reads_its_declared_grid():
    document = json.loads((CHOLLA / "cholla_ridge.stb-intermediate.json").read_text())
    field = heightmap_field(document, CHOLLA)
    assert field is not None
    assert field.values.shape == (153, 160)
    assert field.origin_m == pytest.approx((-475.6006417198976, -875.7068889655801))


def write(tmp_path, values, **over):
    (tmp_path / "h.bin").write_bytes(np.asarray(values, "<f4").tobytes())
    fields = {"file": "h.bin", "cols": 2, "rows": 1, "spacingM": 1.0, "originM": [0.0, 0.0]}
    return {"terrain": {"heightmap": {**fields, **over}}}


def test_no_heightmap_is_none(tmp_path):
    assert heightmap_field({}, tmp_path) is None
    assert heightmap_field({"terrain": {}}, tmp_path) is None


def test_small_heightmap_reads(tmp_path):
    field = heightmap_field(write(tmp_path, [1.0, 2.0]), tmp_path)
    assert field is not None
    assert list(field.values[0]) == [1.0, 2.0]


@pytest.mark.parametrize(
    ("values", "over", "message"),
    [
        ([1.0, 2.0], {"cols": None}, "incomplete"),
        ([1.0, 2.0], {"cols": 0}, "out of range"),
        ([1.0, 2.0], {"cols": 10**7}, "out of range"),
        ([1.0, 2.0], {"spacingM": 0.0}, "above zero"),
        ([1.0, 2.0], {"originM": [0.0, float("inf")]}, "finite"),
        ([1.0, 2.0], {"file": "../h.bin"}, "file name"),
        ([1.0, 2.0], {"file": "missing.bin"}, "unreadable"),
        ([1.0], {}, "bytes"),
        ([1.0, float("nan")], {}, "not finite"),
    ],
)
def test_bad_heightmaps_are_refused(tmp_path, values, over, message):
    with pytest.raises(FieldError, match=message):
        heightmap_field(write(tmp_path, values, **over), tmp_path)
