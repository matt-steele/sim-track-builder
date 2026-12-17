"""The CC0 desert scatter pack and its rules (T-40; FR-8, NFR-5)."""

import json

import pytest

from stb_plus.scatter import DEFAULT_PACK, RuleError, load_scatter_pack


def test_the_desert_pack_loads_with_a_texture_for_every_rule():
    pack = load_scatter_pack()
    kinds = [rule.kind for rule in pack.settings.rules]
    assert kinds == ["grass", "shrub", "rock", "boulder"]
    for rule in pack.settings.rules:
        assert pack.tile_m(rule.texture) > 0
        # A merged mesh stops drawing by its centre's distance: chunks stay short.
        assert (rule.chunk_m or pack.settings.chunk_m) <= rule.lod_out_m
    assert pack.style.licence == "CC0-1.0"


def test_a_rule_naming_a_missing_texture_is_refused(tmp_path):
    folder = tmp_path / "pack"
    folder.mkdir()
    manifest = json.loads((DEFAULT_PACK / "pack.json").read_text())
    for entry in manifest["textures"]:
        (folder / entry["file"]).write_bytes((DEFAULT_PACK / entry["file"]).read_bytes())
    (folder / "LICENSE.txt").write_text("CC0")
    manifest["scatter"]["kinds"][0]["texture"] = "moss"
    (folder / "pack.json").write_text(json.dumps(manifest))
    with pytest.raises(RuleError, match="moss"):
        load_scatter_pack(folder)
