"""Scatter density by landform: rules thin or thicken in washes, hollows and steeps."""

from __future__ import annotations

import copy
from dataclasses import replace

import numpy as np
import pytest

from scatter_site import rule, settings, site
from stb_plus.scatter import LANDFORMS, RuleError, settings_from
from stb_plus.scatter.landforms import landform_factor, peak_factor
from stb_plus.scatter.place import place_rule
from test_scatter_rules import MANIFEST

WEIGHTS = (("hollow", 2.0), ("wash", 0.0))


def _east_is_wash(x: np.ndarray, z: np.ndarray) -> dict[str, np.ndarray]:
    """Full wash east of x = 0, full hollow north of z = 0."""
    return {"wash": (x > 0).astype(float), "hollow": (z < 0).astype(float)}


def test_factors_run_from_one_to_the_weight_and_multiply() -> None:
    found = {"wash": np.array([0.0, 0.5, 1.0, 0.0]), "hollow": np.array([0.0, 0.0, 0.0, 1.0])}
    assert landform_factor(WEIGHTS, found, 4).tolist() == [1.0, 0.5, 0.0, 2.0]
    assert landform_factor(WEIGHTS, {}, 2).tolist() == [1.0, 1.0]
    assert peak_factor(WEIGHTS) == 2.0
    assert peak_factor(()) == 1.0


def test_a_rule_reads_its_landform_weights() -> None:
    manifest = copy.deepcopy(MANIFEST)
    manifest["scatter"]["kinds"][0]["landformWeights"] = {"wash": 0, "hollow": 2}
    assert settings_from(manifest).rules[0].landform_weights == WEIGHTS
    assert settings_from(MANIFEST).rules[0].landform_weights == ()


@pytest.mark.parametrize(
    ("table", "message"),
    [([1], "must be an object"), ({"lake": 1}, str(LANDFORMS[0])), ({"wash": 99}, "outside")],
)
def test_bad_landform_weights_are_named(table, message) -> None:
    manifest = copy.deepcopy(MANIFEST)
    manifest["scatter"]["kinds"][0]["landformWeights"] = table
    with pytest.raises(RuleError, match=message):
        settings_from(manifest)


def test_placement_leaves_washes_bare_and_thickens_hollows() -> None:
    shaped = replace(site(), landforms_at=_east_is_wash)
    plain = place_rule(rule(), settings(), shaped)
    weighted = place_rule(rule(landform_weights=WEIGHTS), settings(), shaped)
    x, z = weighted.positions[:, 0], weighted.positions[:, 2]
    assert len(x) > 50
    assert (x <= 0).all()
    west = plain.positions[plain.positions[:, 0] <= 0]
    # Twice the density in the hollow half, the plain density in the other.
    assert (z < 0).sum() > 1.5 * (west[:, 2] < 0).sum()
    assert (z > 0).sum() == pytest.approx((west[:, 2] > 0).sum(), rel=0.25)
    # A site with no landforms, or a rule with no weights, places as before.
    bare = place_rule(rule(landform_weights=WEIGHTS), settings(), site())
    np.testing.assert_array_equal(bare.positions, place_rule(rule(), settings(), site()).positions)
