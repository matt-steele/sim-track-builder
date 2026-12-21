"""Style packs (T-19; FR-9, NFR-5): the repository's pack loads; broken packs are refused."""

import hashlib
import json
import shutil
from pathlib import Path

import numpy as np
import pytest

from stb_plus.core import TextureRecipe, build_texture, decode_dds, load_pack, pack_problems
from stb_plus.core.paint import ChainLink, Paint
from test_png import encode

PACK = Path(__file__).resolve().parents[1] / "assets" / "packs" / "tier1_asphalt"


def test_the_tier1_asphalt_pack_loads_with_its_licence():
    pack = load_pack(PACK)
    assert pack.licence == "CC0-1.0"
    assert "CC0" in pack.licence_text
    assert set(pack.textures) == {"detail", "detailNormal"}
    detail = decode_dds(pack.textures["detail"].data)
    assert detail[0].shape == (1024, 1024, 4)
    assert pack.textures["detail"].tile_m == 2.0


@pytest.fixture
def copy(tmp_path):
    """A writable copy of the repository's pack."""
    return Path(shutil.copytree(PACK, tmp_path / "tier1_asphalt"))


def _edit(folder, change):
    manifest = json.loads((folder / "pack.json").read_text())
    change(manifest)
    (folder / "pack.json").write_text(json.dumps(manifest))


def test_each_kind_of_broken_pack_is_flagged(copy):
    assert pack_problems(copy) == []
    (copy / "extra.png").write_bytes(b"x")
    (copy / "asphalt_track_nm.dds").write_bytes(b"changed")
    _edit(copy, lambda m: m.update(licence="CC-BY-NC-4.0"))
    _edit(copy, lambda m: m["textures"][0]["source"].pop("url"))
    (copy / "LICENSE.txt").unlink()
    problems = "\n".join(pack_problems(copy))
    assert "extra.png is not listed" in problems
    assert "asphalt_track_nm.dds does not match its sha256" in problems
    assert "licence 'CC-BY-NC-4.0' is not allowed" in problems
    assert "names no source" in problems
    assert "listed file 'LICENSE.txt' is missing" in problems
    with pytest.raises(ValueError, match="not allowed"):
        load_pack(copy)


def test_a_pack_without_a_manifest_is_flagged(tmp_path):
    assert "no readable pack.json" in pack_problems(tmp_path)[0]


def test_build_texture_levels_brightness_and_refuses_near_black():
    grey = np.full((8, 8, 1), 40)
    data, gain = build_texture(encode(grey, [0] * 8), TextureRecipe("BC1", mean_luma=80))
    assert gain == pytest.approx(2.0)
    assert abs(int(decode_dds(data)[0][0, 0, 0]) - 80) <= 4
    data, gain = build_texture(encode(np.full((4, 4, 4), 200), [0] * 4), TextureRecipe("BC3"))
    assert gain == 1.0
    assert decode_dds(data)[0][0, 0, 3] == 255  # pack textures are opaque
    with pytest.raises(ValueError, match="too dark"):
        build_texture(encode(np.full((4, 4, 3), 1), [0] * 4), TextureRecipe("BC1", mean_luma=90))


def test_a_pack_lists_checks_and_loads_its_models(copy):
    (copy / "rock.obj").write_bytes(b"v 0 0 0\n")
    assert "rock.obj is not listed" in "\n".join(pack_problems(copy))
    digest = hashlib.sha256(b"v 0 0 0\n").hexdigest()
    entry = {"name": "rock", "file": "rock.obj", "sha256": digest, "source": {"url": "u"}}
    _edit(copy, lambda m: m.update(models=[entry]))
    assert pack_problems(copy) == []
    assert load_pack(copy).models == {"rock": b"v 0 0 0\n"}
    _edit(copy, lambda m: m["models"][0].pop("source"))
    assert pack_problems(copy) == ["tier1_asphalt: rock.obj names no source"]


def test_build_texture_draws_chain_link_mips_afresh_and_needs_bc3():
    photo = np.full((16, 16, 3), 120)
    paint = Paint(((1.0, (150, 154, 158)),), mesh=ChainLink(4, 0.1))
    data, _ = build_texture(encode(photo, [0] * 16), TextureRecipe("BC3", paint=paint))
    levels = decode_dds(data)
    assert len(levels) == 5
    assert levels[0][:, :, 3].max() == 255
    assert levels[-1][:, :, 3].max() == 0
    with pytest.raises(ValueError, match="BC3"):
        build_texture(encode(photo, [0] * 16), TextureRecipe("BC1", paint=paint))


def test_a_look_only_pack_needs_a_base_here_and_no_assets_of_its_own(tmp_path):
    folder = tmp_path / "look"
    folder.mkdir()
    (folder / "pack.json").write_text(json.dumps({"extends": "base"}))
    assert "which is not a pack here" in pack_problems(folder)[0]
    (tmp_path / "base").mkdir()
    (tmp_path / "base" / "pack.json").write_text("{}")
    assert pack_problems(folder) == []
    (folder / "extra.dds").write_bytes(b"x")
    assert "not allowed in a look-only pack" in pack_problems(folder)[0]
