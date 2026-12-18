"""Export passes the plan's measured loads to the wear maps (T-125)."""

from dataclasses import replace

import numpy as np

from builders import package_files, write_folder
from stb_plus.build import export_package, prepare
from stb_plus.build.wear_loads import LoadField
from stb_plus.core import load_package
from stb_plus.core.source import FolderSource
from test_build_export import _document


def test_export_gives_the_wear_the_plans_measured_loads(tmp_path, monkeypatch):
    source = FolderSource(write_folder(tmp_path / "src" / "demo", package_files()))
    package = load_package(source)
    plan = prepare(_document(), package)
    field = LoadField(np.arange(3.0), np.zeros(3), np.zeros(3), np.full(3, 20.0))
    seen = []

    def spy(look, grid, source, extras=None):
        seen.append(extras)
        return look

    monkeypatch.setattr("stb_plus.build.package_compose.worn_look", spy)
    export_package(replace(plan, loads=field), package, source, tmp_path / "out")
    assert [extras.loads for extras in seen] == [field]
