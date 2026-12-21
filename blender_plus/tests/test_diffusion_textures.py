"""The drawn textures of the edges pack: energy diffusion layers and the urethane sheet."""

import hashlib
import importlib.util
import json
from pathlib import Path

import numpy as np
import pytest

from stb_plus.core import decode_dds, load_pack

ROOT = Path(__file__).resolve().parents[1]
EDGES = ROOT / "assets" / "packs" / "tier2_edges"
SCRIPT = ROOT / "scripts" / "assets" / "build_diffusion_textures.py"


def _load_script():
    """The generator script as a module (scripts are not on the import path)."""
    spec = importlib.util.spec_from_file_location("build_diffusion_textures", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


drawing = _load_script()


def rng():
    return np.random.default_rng(drawing.SEED)


def test_base_is_the_colour_with_a_little_grain():
    image = drawing.base(drawing.CRASH_GREY, rng())
    assert image.shape == (drawing.SIDE_PX, drawing.SIDE_PX, 3)
    assert image.dtype == np.uint8
    assert np.abs(image.mean(axis=(0, 1)) - drawing.CRASH_GREY).max() < 2.0
    assert 0.5 < image.std() < 3 * drawing.GRAIN


def test_crash_is_grey_and_standoff_is_red():
    crash, standoff = drawing.crash(rng()), drawing.standoff(rng())
    assert np.ptp(crash[10:-10, 10:-10].mean(axis=(0, 1))) < 5
    red, green, blue = standoff[10:-10, 10:-10].mean(axis=(0, 1))
    assert red > 2 * green
    assert red > 2 * blue
    # Each has a darker joint line along its top edge.
    assert crash[0].mean() < crash[10:-10].mean()
    assert standoff[0].mean() < standoff[10:-10].mean()


def test_urethane_is_black_with_a_grid_of_bolts():
    image = drawing.urethane(rng())
    step = drawing.SIDE_PX // drawing.BOLTS_PER_SIDE
    centre = step // 2
    assert tuple(image[centre, centre]) == drawing.BOLT_GREY
    assert tuple(image[centre + step, centre + step]) == drawing.BOLT_GREY
    assert image[centre + step // 2, centre + step // 2].mean() < 60  # between bolts


def test_bolts_draws_in_place_on_the_given_image():
    image = np.zeros((drawing.SIDE_PX, drawing.SIDE_PX, 3), dtype=np.uint8)
    drawing.bolts(image)
    count = int((image[:, :, 0] == drawing.BOLT_GREY[0]).sum())
    assert count > 0
    assert count % drawing.BOLTS_PER_SIDE**2 == 0


def test_the_ad_panel_is_generic_blue_and_white_stripes_on_grey():
    image = drawing.crash_ad(rng())
    colours = {tuple(px) for px in image.reshape(-1, 3)}
    assert drawing.AD_BLUE in colours
    assert drawing.AD_WHITE in colours
    assert tuple(image[1, 1]) != drawing.AD_BLUE  # the margin stays grey


def test_every_role_has_a_drawing():
    assert set(drawing.DRAWINGS) == {"crash", "standoff", "crashAd", "urethane"}


def test_the_shipped_textures_are_what_the_script_draws(tmp_path):
    manifest = json.loads((EDGES / "pack.json").read_text(encoding="utf-8"))
    entries = [t for t in manifest["textures"] if "procedural" in t]
    assert {t["role"] for t in entries} == set(drawing.DRAWINGS)
    for entry in entries:
        data = drawing.build(entry, tmp_path)
        assert data == (EDGES / entry["file"]).read_bytes()
        assert hashlib.sha256(data).hexdigest() == entry["sha256"]
        assert (tmp_path / entry["file"]).read_bytes() == data


def test_main_redraws_and_records_each_checksum(tmp_path, capsys):
    for name in ("pack.json", "LICENSE.txt"):
        (tmp_path / name).write_bytes((EDGES / name).read_bytes())
    manifest = json.loads((tmp_path / "pack.json").read_text(encoding="utf-8"))
    for texture in manifest["textures"]:
        texture["sha256"] = "stale" if "procedural" in texture else texture["sha256"]
    (tmp_path / "pack.json").write_text(json.dumps(manifest), encoding="utf-8")
    assert drawing.main([str(tmp_path)]) == 0
    written = json.loads((tmp_path / "pack.json").read_text(encoding="utf-8"))
    for texture in written["textures"]:
        if "procedural" in texture:
            assert (
                texture["sha256"]
                == hashlib.sha256((tmp_path / texture["file"]).read_bytes()).hexdigest()
            )
    assert capsys.readouterr().out.count("bytes") == len(drawing.DRAWINGS)


def test_the_pack_still_loads_with_the_drawn_textures():
    pack = load_pack(EDGES)
    level = decode_dds(pack.textures["urethane"].data)[0]
    assert level.shape[0] == drawing.SIDE_PX
    with pytest.raises(KeyError):
        pack.textures["nothing"]
