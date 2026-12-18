"""Composing the package: its models can be swapped for the scene's, same files in order."""

from __future__ import annotations

import pytest

from stb_plus.build import compose_package, prepare
from stb_plus.core import open_source
from test_build_kn5_export import _document
from test_build_kn5_marks import marks_package


def test_with_models_takes_the_same_files_and_refuses_others(tmp_path) -> None:
    package = marks_package(tmp_path / "src")
    source = open_source(tmp_path / "src" / "demo")
    composed = compose_package(prepare(_document(), package), package, source)
    pairs = [(m.file, m.kn5) for m in composed.models]
    swapped = composed.with_models(pairs)
    assert swapped.model_files == composed.model_files
    assert [m.kn5 for m in swapped.models] == [kn5 for _, kn5 in pairs]
    with pytest.raises(ValueError, match="are not the package's"):
        composed.with_models([("other.kn5", pairs[0][1])])
