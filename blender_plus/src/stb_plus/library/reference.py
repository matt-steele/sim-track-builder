"""Reference imagery for look development: photos and links by topic and region.

`assets/reference/manifest.json` lists what a thread draws from when it styles a part
of a track: images committed beside it in one folder per topic (CC0 or own work only,
each with its source and checksum) and links to imagery that may not be committed
(real circuits, governing-body documents). Every entry says what to look for in it.
The same format serves a private drop folder outside the repository, where Matt adds
references of any licence (`PRIVATE_LICENCE`) that are read but never committed.
`load_reference` reads a manifest; `Reference.matching` picks entries for a topic and
region; `stb_plus.library.reference_problems` checks a folder.
"""

from __future__ import annotations

import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from stb_plus.library.catalogue import ANY_REGION

REFERENCE_DIR = Path(__file__).resolve().parents[3] / "assets" / "reference"
"""The reference folder in the repository checkout."""
REFERENCE_MANIFEST = "manifest.json"
"""The manifest file inside a reference folder."""
REFERENCE_VERSION = 1
"""The manifest format this code reads."""


@dataclass(frozen=True)
class ReferenceImage:
    """One image: path under the folder, topic, regions, licence, source page and what to see."""

    file: str
    topic: str
    regions: tuple[str, ...]
    licence: str
    url: str
    look_for: str


@dataclass(frozen=True)
class ReferenceLink:
    """Imagery that is only linked: page, topic, regions and what to look for there."""

    url: str
    topic: str
    regions: tuple[str, ...]
    look_for: str


@dataclass(frozen=True)
class Reference:
    """A loaded manifest: its folder, topics with their descriptions, regions, images, links."""

    root: Path
    topics: dict[str, str]
    regions: tuple[str, ...]
    images: tuple[ReferenceImage, ...]
    links: tuple[ReferenceLink, ...]

    def matching(
        self, topic: str, region: str | None = None
    ) -> tuple[tuple[ReferenceImage, ...], tuple[ReferenceLink, ...]]:
        """The images and links on `topic` that suit `region` (any region when None).

        An entry tagged `ANY_REGION` suits every region. Raises KeyError for a topic the
        manifest does not define, so a typo cannot pass as "no reference".
        """
        # Step 1: refuse unknown topics.
        if topic not in self.topics:
            raise KeyError(f"unknown reference topic {topic!r}; topics: {sorted(self.topics)}")
        # Step 2: keep the entries on the topic whose regions include the asked one.
        wanted = None if region is None else {region, ANY_REGION}
        images = tuple(
            image
            for image in self.images
            if image.topic == topic and (wanted is None or wanted & set(image.regions))
        )
        links = tuple(
            link
            for link in self.links
            if link.topic == topic and (wanted is None or wanted & set(link.regions))
        )
        return images, links


def read_manifest(root: Path) -> dict[str, Any]:
    """The raw manifest in `root`. Raises OSError or ValueError if it cannot be read."""
    raw = json.loads((root / REFERENCE_MANIFEST).read_text(encoding="utf-8"))
    if not isinstance(raw, dict):
        raise ValueError(f"{REFERENCE_MANIFEST} is not a JSON object")
    return raw


def load_reference(root: Path = REFERENCE_DIR) -> Reference:
    """Reads the manifest in `root` without checking it (the reference gate does that).

    Raises OSError or ValueError if it cannot be read, KeyError if an entry lacks a field.
    """
    # Step 1: the raw manifest.
    raw = read_manifest(root)
    # Step 2: typed images and links.
    images = tuple(
        ReferenceImage(
            entry["file"],
            entry["topic"],
            tuple(entry["regions"]),
            entry["licence"],
            entry["source"].get("url", ""),
            entry["lookFor"],
        )
        for entry in raw.get("images", [])
    )
    links = tuple(
        ReferenceLink(entry["url"], entry["topic"], tuple(entry["regions"]), entry["lookFor"])
        for entry in raw.get("links", [])
    )
    return Reference(root, dict(raw["topics"]), tuple(raw["regions"]), images, links)


def crop_box(size: tuple[int, int], crop: list[float]) -> tuple[int, int, int, int]:
    """Pixel box (left, top, right, bottom) of a crop given as fractions of `size`.

    `crop` is [left, top, right, bottom], each 0 to 1 of the source's width or height.
    Raises ValueError for a crop outside the image or with no area.
    """
    # Step 1: the fractions must lie in the image and enclose an area.
    left, top, right, bottom = crop
    if not (0 <= left < right <= 1 and 0 <= top < bottom <= 1):
        raise ValueError(f"crop {crop} is not inside the image with an area")
    # Step 2: scale to pixels.
    width, height = size
    return (
        round(left * width),
        round(top * height),
        round(right * width),
        round(bottom * height),
    )
