"""Land cover on the terrain: classes at kn5 points and the layer each draws (FR-18)."""

import numpy as np

from stb_plus.terrain import LAYER_OF_CLASS, LAYERS, UNKNOWN, LandCoverMap, layer_index
from terrain_builders import artefact


def test_without_an_artefact_every_class_is_unknown():
    found = LandCoverMap.from_artefact(None).classes_at(np.array([0.0, 5.0]), np.array([1.0, 2.0]))
    assert found.dtype == np.uint8
    assert list(found) == [UNKNOWN, UNKNOWN]


def test_classes_come_from_the_nearest_artefact_node():
    source = artefact(origin=(0.0, 0.0), spacing=10.0, shape=(2, 2))
    source.land_cover[1, 0] = 10  # the north-west node
    cover = LandCoverMap.from_artefact(source)
    found = cover.classes_at(np.array([1.0, 1.0, 500.0]), np.array([-1.0, -9.0, 500.0]))
    assert list(found) == [60, 10, 60]


def test_every_worldcover_class_has_a_land_layer():
    codes = np.array([0, *LAYER_OF_CLASS, 255], dtype=np.uint8)
    layers = layer_index(codes)
    assert LAYERS.index("editor") not in layers
    assert [LAYERS[i] for i in layers[:3]] == ["bare", "scrub", "scrub"]
    assert LAYERS[layers[-1]] == "bare"
