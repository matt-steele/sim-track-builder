"""Package loading: models, surfaces, UI, hashes and malformed files."""

import hashlib

import pytest

from builders import package_files, write_folder
from stb_plus.core.package import PackageError, load_package
from stb_plus.core.source import FolderSource, SourceError


def load(tmp_path, **changes):
    files = {**package_files(), **changes}
    return load_package(FolderSource(write_folder(tmp_path / "demo", files)))


def test_loads_models_surfaces_ui_and_file_hashes(tmp_path):
    package = load(tmp_path)
    assert package.track_id == "demo"
    assert [(m.file, m.position, m.rotation) for m in package.models] == [
        ("demo.kn5", (0.0, 0.0, 0.0), (0.0, 0.0, 0.0))
    ]
    assert package.models[0].kn5.root.name == "root"
    assert package.surfaces[0].values["KEY"] == "ROAD"
    assert package.ui["name"] == "Demo"
    entry = next(f for f in package.files if f.path == "models.ini")
    data = package_files()["models.ini"]
    assert (entry.size, entry.sha256) == (len(data), hashlib.sha256(data).hexdigest())


def test_missing_position_means_origin(tmp_path):
    package = load(tmp_path, **{"models.ini": b"[MODEL_0]\nFILE=demo.kn5\n"})
    assert package.models[0].position == (0.0, 0.0, 0.0)


@pytest.mark.parametrize(
    ("changes", "message"),
    [
        ({"models.ini": b"; nothing\n"}, "lists no models"),
        ({"models.ini": b"[MODEL_0]\nPOSITION=0,0,0\n"}, "has no FILE"),
        ({"models.ini": b"[MODEL_0]\nFILE=demo.kn5\nPOSITION=1,2\n"}, "is not x,y,z"),
        ({"models.ini": b"[MODEL_0]\nFILE=demo.kn5\nROTATION=a,b,c\n"}, "ROTATION"),
        ({"ui/ui_track.json": b"{broken"}, "ui_track.json"),
        ({"ui/ui_track.json": b"[1, 2]"}, "not a JSON object"),
        ({"data/surfaces.ini": b"\xff\xfe\xfa"}, "not UTF-8"),
    ],
)
def test_malformed_packages_raise_package_error(tmp_path, changes, message):
    with pytest.raises(PackageError, match=message):
        load(tmp_path, **changes)


def test_a_missing_kn5_raises_source_error(tmp_path):
    files = package_files()
    del files["demo.kn5"]
    with pytest.raises(SourceError, match=r"missing demo\.kn5"):
        load_package(FolderSource(write_folder(tmp_path / "demo", files)))
