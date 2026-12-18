"""Checks a reference folder (FR-25, NFR-5): every image sourced, licensed and listed.

The repository's folder may only hold CC0 or own-work images under a size cap; a private
drop folder (`private=True`) may also hold `PRIVATE_LICENCE` images of any size, since
they are read for look development and never committed or shipped.
"""

from __future__ import annotations

import hashlib
from pathlib import Path
from typing import Any

from stb_plus.library.catalogue import ANY_REGION
from stb_plus.library.reference import REFERENCE_MANIFEST, REFERENCE_VERSION, read_manifest

OWN_WORK = "own-work"
"""Licence of an image Matt or this project made; its source names the author, not a URL."""
COMMITTED_LICENCES = ("CC0-1.0", OWN_WORK)
"""Licences an image in the repository may carry: CC0, or made by Matt or this project."""
PRIVATE_LICENCE = "private"
"""Licence of a private drop folder's image that must never be committed (any rights)."""
NAMED_BY_PERSON = frozenset({OWN_WORK, PRIVATE_LICENCE})
"""Licences whose source may name the person who made or supplied the image, not a page."""
MAX_IMAGE_BYTES = 600_000
"""Largest committed image, so the folder stays light for every clone."""
IMAGE_SUFFIXES = frozenset({".jpg", ".jpeg", ".png"})
"""File types a reference image may be."""
UNLISTED_OK = frozenset({REFERENCE_MANIFEST, "README.md", "notes.md"})
"""Files in a reference folder that the manifest does not list."""
HTTPS = "https://"
"""Every source and link is an https URL."""


def reference_problems(root: Path, private: bool = False) -> list[str]:
    """Everything wrong with the reference folder `root`; empty when it passes.

    Checks the manifest version, topics and regions; each image (in its topic's folder,
    an image type, an allowed licence, a source page, what to look for, its sha256, and
    the size cap unless `private`); each link; and that no file is left unlisted.
    """
    # Step 1: the manifest, its version, topics and regions.
    try:
        raw = read_manifest(root)
    except (OSError, ValueError) as error:
        return [f"no readable {REFERENCE_MANIFEST} in {root} ({error})"]
    problems = _header_problems(raw)
    if problems:
        return problems
    topics = set(raw["topics"])
    regions = {*raw["regions"], ANY_REGION}
    # Step 2: every image and link.
    images = _entries(raw, "images")
    for entry in images:
        problems += _image_problems(root, entry, private)
        problems += _tag_problems(entry, topics, regions, str(entry.get("file")))
    for entry in _entries(raw, "links"):
        problems += _link_problems(entry)
        problems += _tag_problems(entry, topics, regions, str(entry.get("url")))
    # Step 3: nothing in the folder that the manifest does not list.
    listed = {str(entry.get("file")) for entry in images}
    for path in sorted(p for p in root.rglob("*") if p.is_file()):
        name = path.relative_to(root).as_posix()
        if name not in listed and name not in UNLISTED_OK:
            problems.append(f"{name}: not listed in {REFERENCE_MANIFEST}")
    return problems


def _header_problems(raw: dict[str, Any]) -> list[str]:
    """Problems with the manifest's version, topics (name to description) and regions."""
    problems = []
    if raw.get("version") != REFERENCE_VERSION:
        problems.append(f"version {raw.get('version')!r} is not {REFERENCE_VERSION}")
    topics = raw.get("topics")
    if not isinstance(topics, dict) or not topics or not all(topics.values()):
        problems.append("topics must map each topic to a description")
    regions = raw.get("regions")
    if not isinstance(regions, list) or not all(isinstance(r, str) for r in regions):
        problems.append("regions must be a list of names")
    return problems


def _entries(raw: dict[str, Any], key: str) -> list[dict[str, Any]]:
    """The manifest's list under `key`, keeping only objects (others fail their own checks)."""
    entries = raw.get(key, [])
    return (
        [entry for entry in entries if isinstance(entry, dict)] if isinstance(entries, list) else []
    )


def _tag_problems(
    entry: dict[str, Any], topics: set[str], regions: set[str], name: str
) -> list[str]:
    """Problems with an entry's topic, regions and what to look for."""
    problems = []
    if entry.get("topic") not in topics:
        problems.append(f"{name}: topic {entry.get('topic')!r} is not among {sorted(topics)}")
    tags = entry.get("regions")
    if not isinstance(tags, list) or not tags or not set(tags) <= regions:
        problems.append(f"{name}: regions {tags!r} are not among {sorted(regions)}")
    if not entry.get("lookFor"):
        problems.append(f"{name}: says nothing under lookFor")
    return problems


def _image_problems(root: Path, entry: dict[str, Any], private: bool) -> list[str]:
    """Problems with one image: place, type, licence, source, checksum and size."""
    # Step 1: the file sits in its topic's folder and is an image.
    name = str(entry.get("file"))
    problems = []
    if not name.startswith(f"{entry.get('topic')}/"):
        problems.append(f"{name}: not in its topic's folder {entry.get('topic')}/")
    if Path(name).suffix.lower() not in IMAGE_SUFFIXES:
        problems.append(f"{name}: not one of {sorted(IMAGE_SUFFIXES)}")
    # Step 2: an allowed licence and a source page.
    allowed = (*COMMITTED_LICENCES, PRIVATE_LICENCE) if private else COMMITTED_LICENCES
    if entry.get("licence") not in allowed:
        problems.append(f"{name}: licence {entry.get('licence')!r} is not among {allowed}")
    source = entry.get("source")
    source = source if isinstance(source, dict) else {}
    if not str(source.get("url", "")).startswith(HTTPS) and not (
        entry.get("licence") in NAMED_BY_PERSON and source.get("author")
    ):
        problems.append(f"{name}: names no https source page (or, for own or private, no person)")
    # Step 3: present, unchanged and small enough.
    path = root / name
    if not path.is_file():
        return [*problems, f"{name}: listed but missing"]
    data = path.read_bytes()
    if hashlib.sha256(data).hexdigest() != entry.get("sha256"):
        problems.append(f"{name}: does not match its sha256")
    if not private and len(data) > MAX_IMAGE_BYTES:
        problems.append(f"{name}: {len(data)} bytes is over the {MAX_IMAGE_BYTES} cap")
    return problems


def _link_problems(entry: dict[str, Any]) -> list[str]:
    """Problems with one link: an https URL."""
    url = str(entry.get("url", ""))
    return [] if url.startswith(HTTPS) else [f"link {url!r}: not an https URL"]
