"""Composing the layered road material in numpy (T-119, FR-35): what each layer does."""

import numpy as np
import pytest

from stb_plus.build.wear_compose import (
    NEUTRAL,
    RECIPE,
    LayerRecipe,
    asphalt_value,
    colour_of,
    compose,
    height_of,
    maps_of,
    normal_of,
    paint_value,
)
from stb_plus.build.wear_masks import blank_layers, encode

FLAT = (128, 128, 255)


def _fields(shape=(4, 6)):
    names = ("rubber", "marbles", "marks", "dust", "crack", "sealant", "joint", "patch")
    fields = {name: np.zeros(shape, dtype=np.float32) for name in names}
    fields |= {"grime": np.zeros(shape), "relief": np.zeros(shape), "painted": np.zeros(shape)}
    fields["tone"] = np.ones(shape, dtype=np.float32)
    return fields


def test_a_road_with_no_wear_composes_neutral_flat_and_unpainted():
    maps = compose(blank_layers(16, 0.05))
    assert np.all(maps.colour == round(NEUTRAL * 255))
    assert np.all(maps.normal == FLAT)
    assert not maps.alpha.any()
    assert np.all(maps.maps == np.rint(np.asarray(RECIPE.maps_base) * 255))
    assert maps.layers is not None


def test_rubber_darkens_and_glosses_dust_lightens_and_dulls():
    fields = _fields()
    plain = asphalt_value(fields, RECIPE)
    fields["rubber"][:, 0] = 1.0
    fields["dust"][:, -1] = 1.0
    worn = asphalt_value(fields, RECIPE)
    assert worn[0, 0, 0] == pytest.approx(1.0 - RECIPE.darkening["rubber"])
    assert worn[0, -1, 0] > plain[0, -1, 0]
    gloss = maps_of(fields, RECIPE)[..., 1]
    assert gloss[0, 0] > gloss[0, 2] > gloss[0, -1]


def test_sealant_draws_its_own_tone_and_paint_draws_over_the_asphalt():
    fields = _fields()
    fields["sealant"][:] = 1.0
    assert asphalt_value(fields, RECIPE)[0, 0, 0] == pytest.approx(RECIPE.sealant_tone)
    fields["sealant"][:] = 0.0
    fields["painted"][:, :3] = 1.0
    colour, alpha = colour_of(fields, RECIPE)
    assert alpha[0, 0] == round(RECIPE.paint_alpha * 255)
    assert alpha[0, -1] == 0
    assert colour[0, 0, 0] == round(paint_value(fields, RECIPE)[0, 0, 0] * NEUTRAL * 255)
    assert colour[0, -1, 0] == round(NEUTRAL * 255)
    # Through the shader's blend, clean paint draws as the recipe's paint colour.
    blend = (1.0 - RECIPE.paint_alpha) * RECIPE.detail_mean + RECIPE.paint_alpha
    assert paint_value(fields, RECIPE)[0, 0, 0] * blend == pytest.approx(RECIPE.paint_rgb[0])
    fields["rubber"][:] = 1.0
    assert paint_value(fields, RECIPE)[0, 0, 0] * blend < 0.5 * RECIPE.paint_rgb[0]


def test_heights_add_up_from_every_layer_in_the_recipe():
    fields = _fields()
    fields["relief"][:] = 1.0
    fields["rubber"][:] = 1.0
    expected = RECIPE.height_m["relief"] + RECIPE.height_m["rubber"]
    assert height_of(fields, RECIPE)[0, 0] == pytest.approx(expected)
    flat = LayerRecipe(height_m={"relief": 0.0})
    assert not height_of(fields, flat).any()


def test_normals_tilt_down_the_slope_by_central_differences_held_at_the_edges():
    layers = blank_layers(8, 0.05)
    # A ridge of sealant along column 4: the columns beside it tilt away from it.
    layers.images["repair"][:, 4, 1] = 255
    normal = normal_of(layers, slice(0, 8), RECIPE)
    assert normal.shape == (8, 8, 3)
    assert normal[0, 3, 0] < 128 < normal[0, 5, 0]
    assert np.all(normal[:, 4] == normal[0, 4])
    assert np.all(normal[:, 0] == FLAT)
    # A slope along v tilts green, and the rows of one band read the rows beside it.
    layers = blank_layers(8, 0.05)
    layers.images["surface"][:, :, 2] = encode(np.linspace(-1, 1, 8), "relief")[:, None]
    band = normal_of(layers, slice(2, 4), RECIPE)
    whole = normal_of(layers, slice(0, 8), RECIPE)
    assert np.array_equal(band, whole[2:4])
    assert whole[3, 3, 1] < 128


def test_compose_in_bands_matches_one_pass(monkeypatch):
    layers = blank_layers(32, 0.05)
    rng = np.random.default_rng(3)
    for image in layers.images.values():
        image[:] = rng.integers(0, 256, image.shape, dtype=np.uint8)
    whole = compose(layers)
    monkeypatch.setattr("stb_plus.build.wear_compose.BAND_ROWS", 5)
    banded = compose(layers)
    for name in ("colour", "normal", "maps", "alpha"):
        assert np.array_equal(getattr(whole, name), getattr(banded, name)), name
