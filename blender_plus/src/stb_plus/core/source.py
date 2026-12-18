"""Where a track package's files come from: a folder or a fixture zip.

Both kinds implement `PackageSource`, so the readers never care which they have.
Zip members are untrusted: absolute paths, `..` parts and oversized members are
refused before anything is read.
"""

from __future__ import annotations

import zipfile
from pathlib import Path, PurePosixPath
from typing import Protocol

MAX_MEMBER_BYTES = 512 * 1024 * 1024
"""Largest single file accepted from a zip (Mugello's visual kn5 is 369 MB)."""
MAX_TOTAL_BYTES = 2 * 1024 * 1024 * 1024
"""Largest total uncompressed size accepted from a zip."""


class SourceError(ValueError):
    """Raised for a missing file or an unsafe or oversized zip member."""


class PackageSource(Protocol):
    """Read access to the files of one AC1 track folder."""

    name: str
    """The track id: the folder name, or the zip name without `_ac.zip` / `.zip`."""

    def read(self, relative: str) -> bytes:
        """The bytes of `relative` (forward slashes); SourceError if it is missing."""
        ...

    def paths(self) -> list[str]:
        """Every file path in the package, sorted."""
        ...


class FolderSource:
    """A track folder on disk."""

    def __init__(self, folder: Path) -> None:
        """Reads from `folder`, whose name is the track id."""
        self.folder = folder
        self.name = folder.name

    def read(self, relative: str) -> bytes:
        """The bytes of `relative` inside the folder."""
        path = self.folder / _safe(relative)
        if not path.is_file():
            raise SourceError(f"missing {relative}")
        return path.read_bytes()

    def paths(self) -> list[str]:
        """Every file under the folder, as sorted relative POSIX paths."""
        files = (p for p in self.folder.rglob("*") if p.is_file())
        return sorted(p.relative_to(self.folder).as_posix() for p in files)


class ZipSource:
    """A zipped track folder, files at the zip's root (as the fixtures are)."""

    SUFFIXES = ("_ac.zip", ".zip")
    """Endings stripped from the zip's file name to get the track id."""

    def __init__(self, path: Path) -> None:
        """Opens nothing yet: each read opens the zip, so no handle is left open."""
        self.path = path
        lower = path.name.lower()
        self.name = next(
            (path.name[: -len(s)] for s in self.SUFFIXES if lower.endswith(s)), path.stem
        )
        self._sizes = self._check_members()

    def _check_members(self) -> dict[str, int]:
        """Member sizes by path, after refusing unsafe paths and oversized content."""
        with zipfile.ZipFile(self.path) as archive:
            files = [i for i in archive.infolist() if not i.is_dir()]
        sizes = {_safe(i.filename): i.file_size for i in files}
        # Refuse a single huge member or a huge total before any decompression.
        if any(size > MAX_MEMBER_BYTES for size in sizes.values()):
            raise SourceError(f"{self.path.name}: a member exceeds {MAX_MEMBER_BYTES} bytes")
        if sum(sizes.values()) > MAX_TOTAL_BYTES:
            raise SourceError(f"{self.path.name}: content exceeds {MAX_TOTAL_BYTES} bytes")
        return sizes

    def read(self, relative: str) -> bytes:
        """The bytes of member `relative`."""
        key = _safe(relative)
        if key not in self._sizes:
            raise SourceError(f"missing {relative}")
        with zipfile.ZipFile(self.path) as archive:
            return archive.read(key)

    def paths(self) -> list[str]:
        """Every member file, sorted."""
        return sorted(self._sizes)


def open_source(path: Path) -> PackageSource:
    """A source for `path`: a zip file or a folder."""
    if path.is_file() and path.suffix.lower() == ".zip":
        return ZipSource(path)
    if path.is_dir():
        return FolderSource(path)
    raise SourceError(f"{path} is neither a track folder nor a .zip")


def _safe(relative: str) -> str:
    """`relative` as a clean POSIX path; SourceError if it is absolute or climbs out."""
    pure = PurePosixPath(relative.replace("\\", "/"))
    if pure.is_absolute() or ".." in pure.parts or not pure.parts:
        raise SourceError(f"unsafe path {relative!r}")
    return pure.as_posix()
