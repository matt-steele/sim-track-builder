"""Slice delivery: the built package zipped, the renders and report copied, a record.

After a slice merges, its thread builds a fixture from main, renders the standard
preview views and hands the zipped AC package and the pictures over in a folder named
after the slice (`<deliver root>/<slice slug>/`). The build and renders run in Blender
(`scripts/deliver.sh`); this module does the deterministic rest so every delivery has
the same names and the same record.
"""

from __future__ import annotations

import json
import shutil
import zipfile
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from stb_plus.chores.names import ChoreError, delivered_name, slice_slug

ZIP_DATE = (2026, 1, 1, 0, 0, 0)
"""Timestamp stored for every zip entry, so the same package zips to the same bytes."""
ARTEFACT_MANIFEST = "ingest.json"
"""File that marks an ingest artefact folder (`stb_plus.ingest`)."""
PICTURE_SUFFIX = ".png"
"""Suffix of rendered pictures picked up from the preview folder."""
REPORT_WHAT = "report.json"
"""`what` part of the delivered build report's file name."""
PACKAGE_WHAT = "ac.zip"
"""`what` part of the delivered package's file name."""


@dataclass(frozen=True)
class Fixture:
    """A track a delivery builds: its document, its source package, optional terrain."""

    name: str
    """Key in the fixtures file (e.g. `cholla`)."""
    document: Path
    """Intermediate document, relative to the repository root."""
    package: Path
    """The editor's AC export zip, relative to the repository root."""
    terrain: Path | None
    """Ingest artefact (zip or folder) relative to the deliver root, if the track has one."""


@dataclass(frozen=True)
class Delivery:
    """One slice's delivery of one fixture."""

    slice_name: str
    """`<Feature>: <outcome>`; its slug names the folder."""
    root: Path
    """Folder deliveries go to (the project's shared files)."""
    ref: str
    """Branch built (`main` after a merge)."""
    commit: str
    """Commit built."""


def read_fixture(path: Path, name: str) -> Fixture:
    """Fixture `name` from the JSON fixtures file at `path`; ChoreError if unknown."""
    table = json.loads(path.read_text(encoding="utf-8"))
    if name not in table:
        raise ChoreError(f"unknown fixture {name!r}; known: {', '.join(sorted(table))}")
    entry = table[name]
    terrain = entry.get("terrain")
    terrain_path = Path(terrain) if terrain else None
    return Fixture(name, Path(entry["document"]), Path(entry["package"]), terrain_path)


def terrain_folder(source: Path, scratch: Path) -> Path:
    """The artefact folder in `source`, a folder or a zip (unpacked into `scratch`).

    Raises ChoreError when no `ingest.json` is found.
    """
    # Step 1: a zip is unpacked first; an artefact zip holds one hash-named folder.
    if source.is_file():
        with zipfile.ZipFile(source) as archive:
            archive.extractall(scratch)
        source = scratch
    # Step 2: the artefact is the folder holding the manifest, at any depth.
    for manifest in sorted(source.rglob(ARTEFACT_MANIFEST)):
        return manifest.parent
    raise ChoreError(f"{source}: no {ARTEFACT_MANIFEST}, not an ingest artefact")


def zip_package(package: Path, target: Path) -> Path:
    """Zips the package folder as `<track id>/...`, sorted with fixed dates; returns target."""
    files = sorted(path for path in package.rglob("*") if path.is_file())
    if not files:
        raise ChoreError(f"{package}: no files to zip")
    target.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        for path in files:
            name = f"{package.name}/{path.relative_to(package).as_posix()}"
            info = zipfile.ZipInfo(name, ZIP_DATE)
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o644 << 16
            archive.writestr(info, path.read_bytes())
    return target


def delivery_folder(delivery: Delivery) -> Path:
    """`<root>/<slice slug>/`, created if needed."""
    folder = delivery.root / slice_slug(delivery.slice_name)
    folder.mkdir(parents=True, exist_ok=True)
    return folder


def deliver_files(delivery: Delivery, package: Path, pictures: Path, report: Path) -> list[Path]:
    """Zips `package` and copies the pictures and build report into the delivery folder.

    Files are named `<track>_<what>_<ref>_<sha7>` so later deliveries of the same slice
    sit beside earlier ones. Returns the delivered paths, package first.
    """
    folder = delivery_folder(delivery)
    track = package.name

    def named(what: str) -> Path:
        """Delivered path for `what` (`aerial.png`, `ac.zip`, ...)."""
        return folder / delivered_name(track, what, delivery.ref, delivery.commit)

    # Step 1: the package, zipped the way AC's installers expect (one top folder).
    delivered = [zip_package(package, named(PACKAGE_WHAT))]
    # Step 2: every rendered view, then the build report.
    for picture in sorted(pictures.glob(f"*{PICTURE_SUFFIX}")):
        delivered.append(Path(shutil.copyfile(picture, named(picture.name))))
    delivered.append(Path(shutil.copyfile(report, named(REPORT_WHAT))))
    return delivered


def load_json(path: Path) -> Any:
    """The JSON value in `path`."""
    return json.loads(path.read_text(encoding="utf-8"))
