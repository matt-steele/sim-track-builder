"""The whole import: every document input as curves, markers, images and settings."""

from __future__ import annotations

from collections.abc import Mapping
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from stb_plus.source.fields import FieldUse, field_use
from stb_plus.source.images import aerial_photo, heightmap
from stb_plus.source.lines import areas, pit_path, racing_line, terrain_curves, timing_gates
from stb_plus.source.markers import ac_markers, structures, terrain_points
from stb_plus.source.records import SourceCurve, SourceImage, SourceMarker, without
from stb_plus.source.road import centreline, centreline_curve, placed_curves


@dataclass(frozen=True)
class SourceScene:
    """Everything the import puts in the scene.

    Attributes:
        curves: centreline, elements, kerbs, walls, tree bands, racing line, pit lane,
            areas, terrain curves and timing gates.
        markers: grid slots, hotlap start, pit boxes, terrain points and structures.
        images: the heightmap and the aerial photo, when present and readable.
        settings: whole objects kept as scene settings, by field (`meta`, `schema`,
            `sky`, `terrain`, `physics`), without parts imported elsewhere.
        fields: which fields the build reads, which not yet, which are absent.
        problems: inputs present but not imported, and why.

    """

    curves: list[SourceCurve]
    markers: list[SourceMarker]
    images: list[SourceImage]
    settings: Mapping[str, Mapping[str, Any]]
    fields: FieldUse
    problems: list[str] = field(default_factory=list)

    def summary(self) -> dict[str, Any]:
        """The import's report entry: counts by kind, images, unused fields, problems."""
        kinds: dict[str, int] = {}
        for kind in [item.kind for item in self.curves] + [item.kind for item in self.markers]:
            kinds[kind] = kinds.get(kind, 0) + 1
        return {
            "items": dict(sorted(kinds.items())),
            "images": [image.kind for image in self.images],
            "settings": sorted(self.settings),
            "unusedFields": list(self.fields.unused),
            "absentFields": list(self.fields.absent),
            "problems": self.problems,
        }


def settings(document: Mapping[str, Any]) -> dict[str, Mapping[str, Any]]:
    """Whole objects kept as settings; terrain without its curves, points and heightmap."""
    kept: dict[str, Mapping[str, Any]] = {
        key: document[key] for key in ("meta", "schema", "sky", "physics") if key in document
    }
    if "terrain" in document:
        kept["terrain"] = without(document["terrain"], "curves", "points", "heightmap")
    return kept


def source_scene(document: Mapping[str, Any], folder: Path) -> SourceScene:
    """Every input of `document` (whose sidecars sit in `folder`) as scene records."""
    line = centreline(document)
    curves = [centreline_curve(line, document), *placed_curves(document, line)]
    curves += racing_line(document) + pit_path(document) + areas(document)
    curves += terrain_curves(document) + timing_gates(document)
    markers = ac_markers(document) + terrain_points(document) + structures(document)
    heights, problems = heightmap(document, folder)
    photo, missing = aerial_photo(document, folder)
    return SourceScene(
        curves,
        markers,
        heights + photo,
        settings(document),
        field_use(document),
        problems + missing,
    )
