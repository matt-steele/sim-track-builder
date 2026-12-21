"""scripts/assets/drop_level_planes.py: rewrites model OBJs and their manifest checksums."""

import hashlib
import importlib.util
import json
from pathlib import Path

from stb_plus.core import MANIFEST
from stb_plus.scatter import CardView, card_shape, read_obj, write_obj

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "assets" / "drop_level_planes.py"
SIDE = CardView(0.0, 2.0, 1.0, (0.0, 0.0, 0.5, 0.5))
TOP = CardView(0.0, 2.0, 2.0, (0.0, 0.5, 0.5, 1.0), lift_m=0.6)


def _script():
    spec = importlib.util.spec_from_file_location("drop_level_planes", SCRIPT)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _pack(folder: Path) -> None:
    models = []
    for name, views in (("tree_a", [SIDE, TOP]), ("tree_b", [SIDE])):
        (folder / f"{name}.obj").write_text(write_obj(card_shape(views)), encoding="utf-8")
        models.append({"name": name, "file": f"{name}.obj", "sha256": "old"})
    (folder / MANIFEST).write_text(json.dumps({"models": models}), encoding="utf-8")


def test_strip_models_rewrites_only_models_that_had_a_level_plane(tmp_path):
    _pack(tmp_path)
    changed = _script().strip_models(tmp_path, ["tree_a", "tree_b"])
    manifest = json.loads((tmp_path / MANIFEST).read_text(encoding="utf-8"))
    entries = {m["name"]: m for m in manifest["models"]}
    data = (tmp_path / "tree_a.obj").read_bytes()
    assert changed == 1
    assert entries["tree_a"]["sha256"] == hashlib.sha256(data).hexdigest()
    assert entries["tree_b"]["sha256"] == "old"
    assert len(read_obj(data.decode("utf-8")).triangles) == 4


def test_main_needs_a_pack_and_a_model(capsys):
    assert _script().main(["drop_level_planes.py", "pack"]) == 2
    assert "usage" in capsys.readouterr().err


def test_main_reports_the_changed_count(tmp_path, capsys):
    _pack(tmp_path)
    assert _script().main(["x", str(tmp_path), "tree_a"]) == 0
    assert "1 model(s) changed" in capsys.readouterr().out
