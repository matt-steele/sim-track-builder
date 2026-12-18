"""The editor's document as scene records: curves, markers, images and settings.

Public entry point of the `source` category; no Blender dependency. The import step of
the Blender build (`stb_plus.blender.source`) puts these in the STB source collection,
so the scene holds every input with its ids (Blender-first plan, slice 2), and reports
the fields no stage reads yet.
"""

from stb_plus.source.fields import READERS, FieldUse, field_use
from stb_plus.source.lines import LOADS as RACING_LOADS
from stb_plus.source.lines import racing_record
from stb_plus.source.records import SourceCurve, SourceImage, SourceMarker
from stb_plus.source.scene import SourceScene, source_scene

__all__ = [
    "RACING_LOADS",
    "READERS",
    "FieldUse",
    "SourceCurve",
    "SourceImage",
    "SourceMarker",
    "SourceScene",
    "field_use",
    "racing_record",
    "source_scene",
]
