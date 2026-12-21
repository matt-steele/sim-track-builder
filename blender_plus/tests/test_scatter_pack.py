"""The CC0 desert scatter pack, its rules, looks and models (T-40, T-65; FR-8, NFR-5)."""

import hashlib
import json
import shutil

import numpy as np
import pytest

from stb_plus.scatter import DEFAULT_PACK, RuleError, load_scatter_pack
from test_scatter_models import QUAD


def test_the_desert_pack_loads_with_a_texture_for_every_rule():
    pack = load_scatter_pack()
    kinds = [rule.kind for rule in pack.settings.rules]
    assert kinds == ["grass", "shrub", "rock", "boulder", "tree"]
    # The desert's trees stand in the editor's tree bands, in place of its green cards.
    assert [r.kind for r in pack.settings.rules if r.in_bands] == ["tree"]
    assert pack.replaces_trees is True
    # The trees follow each band's species mix (T-284): quiver trees stand for the
    # pine share (tall trunk, layered crown), the searsia trees for the broadleaf share.
    tree = next(r for r in pack.settings.rules if r.kind == "tree")
    assert tree.species == ("pine", "pine", "broadleaf", "broadleaf")
    assert len(tree.species) == tree.variants
    for rule in pack.settings.rules:
        assert pack.tile_m(rule.texture) > 0
        # A merged mesh stops drawing by its centre's distance: chunks stay short.
        assert (rule.chunk_m or pack.settings.chunk_m) <= rule.lod_out_m
    assert pack.style.licence == "CC0-1.0"


def test_the_desert_pack_draws_scanned_rocks_and_alpha_tested_cards():
    pack = load_scatter_pack()
    assert pack.looks["rock"].normal == "rockNormal"
    assert pack.looks["shrub"].alpha_ref == 0.5
    assert pack.looks["grass"].shadows is False
    for rule in pack.settings.rules:
        shapes = pack.shapes(rule)
        assert rule.shape == "model"
        assert len(shapes) == rule.variants == len(rule.radii)
        assert rule.class_weights or rule.in_bands  # band trees follow the bands
        for shape in shapes:
            assert shape.normals is not None
            assert 0.0 <= shape.uvs.min() <= shape.uvs.max() <= 1.0
            # Models stand on their base.
            assert shape.positions[:, 1].min() >= -0.01
            assert shape.positions[:, 1].max() > 0.05


def _copy(tmp_path, change):
    folder = shutil.copytree(DEFAULT_PACK, tmp_path / "pack")
    manifest = json.loads((folder / "pack.json").read_text())
    change(manifest, folder)
    (folder / "pack.json").write_text(json.dumps(manifest))
    return folder


def _with_model(manifest, folder):
    """The pack with a one-quad model `quad` for the rock rule and procedural grass."""
    (folder / "quad.obj").write_bytes(QUAD.encode())
    digest = hashlib.sha256(QUAD.encode()).hexdigest()
    source = {"url": "https://example.invalid/quad"}
    model = {"name": "quad", "file": "quad.obj", "sha256": digest, "source": source}
    manifest["models"] = [*manifest.get("models", []), model]
    rule = manifest["scatter"]["kinds"][2]
    rule.update(shape="model", models=["quad"], radiusM=0.0)
    manifest["scatter"]["kinds"][0].update(shape="grass", variants=3, radiusM=0.45)


def test_model_rules_draw_the_pack_models_with_their_own_footprint(tmp_path):
    pack = load_scatter_pack(_copy(tmp_path, _with_model))
    rule = pack.settings.rules[2]
    (shape,) = pack.shapes(rule)
    assert shape.normals is not None
    plan = np.linalg.norm(shape.positions[:, [0, 2]], axis=1).max()
    assert rule.radii == pytest.approx((plan,))
    assert pack.looks["rock"].normal == "rockNormal"
    # Procedural rules keep their shapes and the hand-set radius.
    grass = pack.settings.rules[0]
    assert grass.radii == ()
    assert len(pack.shapes(grass)) == grass.variants


def test_a_rule_naming_a_missing_texture_is_refused(tmp_path):
    folder = _copy(tmp_path, lambda m, f: m["scatter"]["kinds"][0].update(texture="moss"))
    with pytest.raises(RuleError, match="moss"):
        load_scatter_pack(folder)


def test_a_look_naming_a_missing_normal_map_is_refused(tmp_path):
    def change(manifest, folder):
        _with_model(manifest, folder)
        manifest["scatter"]["looks"][0]["normal"] = "lichen"

    with pytest.raises(RuleError, match="lichen"):
        load_scatter_pack(_copy(tmp_path, change))


def test_a_rule_naming_a_missing_model_is_refused(tmp_path):
    def change(manifest, folder):
        _with_model(manifest, folder)
        manifest["scatter"]["kinds"][2]["models"] = ["cactus"]

    with pytest.raises(RuleError, match="cactus"):
        load_scatter_pack(_copy(tmp_path, change))


def test_the_temperate_pack_replaces_the_editor_trees_with_scanned_band_trees():
    pack = load_scatter_pack(DEFAULT_PACK.parent / "tier2_scatter_temperate")
    kinds = [rule.kind for rule in pack.settings.rules]
    assert kinds == ["grass", "shrub", "rock", "boulder", "understory", "tree"]
    # Like the desert's, its trees stand only in the editor's tree bands, in place of its cards.
    assert [r.kind for r in pack.settings.rules if r.in_bands] == ["understory", "tree"]
    # Both follow each band's density and species mix (T-89), the understory its shrubs.
    species = {r.kind: set(r.species) for r in pack.settings.rules if r.species}
    assert species == {"understory": {"shrub"}, "tree": {"pine", "cypress", "broadleaf"}}
    assert pack.replaces_trees is True
    assert pack.looks["tree"].alpha_ref == 0.5
    assert pack.style.licence == "CC0-1.0"
    for rule in pack.settings.rules:
        assert len(pack.shapes(rule)) == rule.variants
    # Broadleaf scans of different sizes: cards keep each scan's own height, so they differ.
    heights = [s.positions[:, 1].max() for s in pack.shapes(pack.settings.rules[-1])]
    assert max(heights) > 1.5 * min(heights)
    assert min(heights) > 3.0


RECIPE_SLACK = 1.25
"""Most triangles a decimated rock may carry, as a share of its recipe's target."""


@pytest.mark.parametrize("name", ["tier2_scatter_desert", "tier2_scatter_temperate"])
def test_every_decimated_rock_keeps_to_its_recipe(name):
    # A decimation that silently fails ships a full scan (tens of thousands of faces).
    folder = DEFAULT_PACK.parent / name
    recipe = json.loads((folder / "pack.json").read_text())["build"]["rocks"]["models"]
    for model in recipe:
        text = (folder / f"{model['name']}.obj").read_text()
        faces = sum(1 for line in text.splitlines() if line.startswith("f "))
        assert 0 < faces <= model["triangles"] * RECIPE_SLACK, (model["name"], faces)
