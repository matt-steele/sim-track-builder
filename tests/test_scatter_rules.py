"""Scatter rules read from a pack manifest (T-39; FR-8)."""

import copy

import numpy as np
import pytest

from stb_plus.scatter import RuleError, settings_from

KIND = {
    "kind": "rock",
    "shape": "rock",
    "texture": "rock",
    "densityPerHa": 10,
    "edgeM": [5, 50],
    "maxSlopeDeg": 30,
    "classes": [20, 60],
    "scale": [0.5, 1.0],
    "radiusM": 1.2,
    "sinkM": 0.05,
    "lodOutM": 300,
    "variants": 3,
}
MANIFEST = {"scatter": {"seed": 4, "chunkM": 200, "tileM": 64, "clearanceM": 1, "kinds": [KIND]}}


def test_settings_read_every_field():
    settings = settings_from(MANIFEST)
    assert (settings.seed, settings.chunk_m, settings.tile_m, settings.clearance_m) == (
        4,
        200.0,
        64.0,
        1.0,
    )
    (rule,) = settings.rules
    assert rule.edge_m == (5.0, 50.0)
    assert rule.classes == frozenset({20, 60})
    assert rule.variants == 3
    assert rule.chunk_m is None
    assert rule.in_bands is False


def test_a_rule_may_stand_in_the_tree_bands_only():
    manifest = copy.deepcopy(MANIFEST)
    manifest["scatter"]["kinds"][0]["bands"] = True
    assert settings_from(manifest).rules[0].in_bands is True


def test_a_rule_may_set_its_own_chunk_length():
    manifest = copy.deepcopy(MANIFEST)
    manifest["scatter"]["kinds"][0]["chunkM"] = 50
    assert settings_from(manifest).rules[0].chunk_m == 50.0


def _broken(path, value):
    manifest = copy.deepcopy(MANIFEST)
    target = manifest["scatter"]
    *parents, last = path
    for key in parents:
        target = target[key]
    if value is None:
        del target[last]
    else:
        target[last] = value
    return manifest


@pytest.mark.parametrize(
    ("path", "value", "message"),
    [
        (("seed",), 1.5, "whole number"),
        (("seed",), -1, "outside"),
        (("seed",), True, "must be a number"),
        (("chunkM",), float("nan"), "outside"),
        (("kinds",), [], "unique names"),
        (("kinds",), [KIND, KIND], "unique names"),
        (("kinds",), {"a": 1}, "must be a list"),
        (("kinds",), ["rock"], "must be an object"),
        (("kinds", 0, "shape"), "tree", "shape"),
        (("kinds", 0, "classes"), [300], "land-cover codes"),
        (("kinds", 0, "edgeM"), [50, 5], "runs backwards"),
        (("kinds", 0, "edgeM"), [5], "two numbers"),
        (("kinds", 0, "kind"), "", "must be a name"),
        (("kinds", 0, "densityPerHa"), 1e9, "outside"),
        (("kinds", 0, "texture"), None, "must be a name"),
        (("kinds", 0, "bands"), "yes", "bands must be true or false"),
    ],
)
def test_bad_settings_are_named(path, value, message):
    with pytest.raises(RuleError, match=message):
        settings_from(_broken(path, value))


def test_a_manifest_without_rules_is_refused():
    with pytest.raises(RuleError, match="no 'scatter' section"):
        settings_from({})


def test_model_rules_take_their_variants_from_the_models_named():
    manifest = copy.deepcopy(MANIFEST)
    kind = manifest["scatter"]["kinds"][0]
    kind.update(shape="model", models=["a", "b"], classWeights={"20": 2, "60": 0.5})
    del kind["radiusM"], kind["variants"]
    (rule,) = settings_from(manifest).rules
    assert (rule.models, rule.variants, rule.radius_m) == (("a", "b"), 2, 0.0)
    assert rule.class_weights == ((20, 2.0), (60, 0.5))
    assert rule.peak_weight() == 2.0
    assert rule.weight_of(np.array([20, 60, 30])).tolist() == [2.0, 0.5, 0.0]


def test_without_weights_a_class_is_in_or_out():
    (rule,) = settings_from(MANIFEST).rules
    assert rule.peak_weight() == 1.0
    assert rule.weight_of(np.array([20, 30])).tolist() == [1.0, 0.0]
    manifest = copy.deepcopy(MANIFEST)
    manifest["scatter"]["kinds"][0]["classes"] = []
    assert settings_from(manifest).rules[0].weight_of(np.array([30])).tolist() == [1.0]


@pytest.mark.parametrize(
    ("change", "message"),
    [
        ({"shape": "model", "models": []}, "models must be"),
        ({"shape": "model", "models": ["a", "a"]}, "models must be"),
        ({"classWeights": [1]}, "must be an object"),
        ({"classWeights": {"grass": 1}}, "land-cover codes"),
        ({"classWeights": {"20": 99}}, "outside"),
    ],
)
def test_bad_models_and_weights_are_named(change, message):
    manifest = copy.deepcopy(MANIFEST)
    manifest["scatter"]["kinds"][0].update(change)
    with pytest.raises(RuleError, match=message):
        settings_from(manifest)


def test_a_rule_may_follow_the_bands_by_species_and_gain():
    manifest = copy.deepcopy(MANIFEST)
    kind = manifest["scatter"]["kinds"][0]
    kind.update(shape="model", models=["a", "b"], species=["pine", "shrub"], bandGain=3)
    rule = settings_from(manifest).rules[0]
    assert (rule.species, rule.band_gain, rule.in_bands) == (("pine", "shrub"), 3.0, True)
    assert settings_from(MANIFEST).rules[0].species == ()


def test_species_must_name_a_known_species_for_each_model():
    for species in (["pine"], ["pine", "oak"]):
        manifest = copy.deepcopy(MANIFEST)
        manifest["scatter"]["kinds"][0].update(shape="model", models=["a", "b"], species=species)
        with pytest.raises(RuleError, match="species"):
            settings_from(manifest)
