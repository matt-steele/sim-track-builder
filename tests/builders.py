"""Test-only builders for small, valid AC1 files (kn5, AI lines) and track packages."""

from __future__ import annotations

import json
import struct
import zipfile
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np


def string(text: str) -> bytes:
    """An AC1 string: int32 length then the bytes."""
    data = text.encode()
    return struct.pack("<i", len(data)) + data


@dataclass
class MeshSpec:
    """A mesh node to write: positions (n, 3) and a flat index list."""

    name: str
    positions: list[list[float]]
    indices: list[int]
    material_id: int = 0


@dataclass
class DummySpec:
    """A transform node to write, with its children."""

    name: str
    matrix: np.ndarray = field(default_factory=lambda: np.identity(4))
    children: list[DummySpec | MeshSpec] = field(default_factory=list)


def mesh_record(spec: MeshSpec, children: int = 0) -> bytes:
    """The bytes of one static mesh node."""
    head = struct.pack("<i", 2) + string(spec.name) + struct.pack("<iB", children, 1)
    body = bytes([1, 1, 0]) + struct.pack("<i", len(spec.positions))
    for x, y, z in spec.positions:
        body += struct.pack("<11f", x, y, z, 0, 1, 0, 0, 0, 1, 0, 0)
    body += struct.pack("<i", len(spec.indices)) + struct.pack(
        f"<{len(spec.indices)}H", *spec.indices
    )
    body += struct.pack("<ii", spec.material_id, 0) + struct.pack("<ff", 0, 1e6)
    body += struct.pack("<4f", 0, 0, 0, 1) + bytes([1])
    return head + body


def node_bytes(spec: DummySpec | MeshSpec) -> bytes:
    """A node and its children, depth first."""
    if isinstance(spec, MeshSpec):
        return mesh_record(spec)
    head = struct.pack("<i", 1) + string(spec.name) + struct.pack("<iB", len(spec.children), 1)
    head += np.asarray(spec.matrix, dtype="<f4").tobytes()
    return head + b"".join(node_bytes(child) for child in spec.children)


def material_bytes(name: str, shader: str = "ksPerPixel") -> bytes:
    """One material with a ksDiffuse property and a txDiffuse sampler."""
    data = string(name) + string(shader) + bytes([0, 0]) + struct.pack("<i", 0)
    data += struct.pack("<i", 1) + string("ksDiffuse") + struct.pack("<f", 0.5) + bytes(36)
    data += struct.pack("<i", 1) + string("txDiffuse") + struct.pack("<i", 0) + string("a.dds")
    return data


def kn5_bytes(root: DummySpec, materials: tuple[str, ...] = ("road",)) -> bytes:
    """A whole kn5 v6 file with one texture, the given materials and the node tree."""
    data = b"sc6969" + struct.pack("<ii", 6, 0)
    data += struct.pack("<i", 1) + struct.pack("<i", 0) + string("a.dds")
    data += struct.pack("<i", 4) + b"DDS "
    data += struct.pack("<i", len(materials)) + b"".join(material_bytes(m) for m in materials)
    return data + node_bytes(root)


def translation(x: float, y: float, z: float) -> np.ndarray:
    """A row-vector translation matrix (AC1 keeps translation in the last row)."""
    matrix = np.identity(4)
    matrix[3, :3] = (x, y, z)
    return matrix


def sample_tree() -> DummySpec:
    """A root with a road quad, a moved dummy holding a marker mesh, and a visual mesh."""
    quad = MeshSpec("1ROAD0", [[0, 0, 0], [10, 0, 0], [10, 0, 10], [0, 0, 10]], [0, 1, 2, 0, 2, 3])
    marker = MeshSpec("AC_START_0", [[0, 0, 0], [0, 1, 0], [1, 0, 0]], [0, 1, 2])
    start = DummySpec("AC_START_0", translation(5, 2, 5), [marker])
    trees = MeshSpec("TREES_0", [[0, 0, 0], [0, 1, 0], [1, 0, 0]], [0, 1, 2])
    return DummySpec("root", children=[quad, start, trees])


def ai_bytes(
    positions: list[list[float]], left: float = 6.0, right: float = 6.0, speed: float = 0.0
) -> bytes:
    """A version 7 AI line through `positions`, forward +Z, with constant edge distances."""
    data = struct.pack("<4i", 7, len(positions), 0, 0)
    for index, (x, y, z) in enumerate(positions):
        data += struct.pack("<4fi", x, y, z, float(index), index)
    data += struct.pack("<i", len(positions))
    for _ in positions:
        detail = [0.0] * 18
        detail[0], detail[5], detail[6] = speed, left, right
        detail[13:16] = [0.0, 0.0, 1.0]
        data += struct.pack("<18f", *detail)
    return data


SURFACES = "[SURFACE_0]\r\nKEY=ROAD\r\nFRICTION=0.99\r\nIS_VALID_TRACK=1\r\n"
MODELS = "[MODEL_0]\r\nFILE=demo.kn5\r\nPOSITION=0,0,0\r\nROTATION=0,0,0\r\n"


def package_files() -> dict[str, bytes]:
    """The files of a minimal valid track package called `demo`."""
    return {
        "models.ini": MODELS.encode(),
        "demo.kn5": kn5_bytes(sample_tree()),
        "data/surfaces.ini": SURFACES.encode(),
        "ui/ui_track.json": json.dumps({"name": "Demo", "run": "clockwise"}).encode(),
    }


def write_folder(root: Path, files: dict[str, bytes]) -> Path:
    """Writes `files` under `root` and returns `root`."""
    for relative, data in files.items():
        path = root / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
    return root


def write_zip(path: Path, files: dict[str, bytes]) -> Path:
    """Writes `files` into a zip at `path` and returns `path`."""
    with zipfile.ZipFile(path, "w") as archive:
        for relative, data in files.items():
            archive.writestr(relative, data)
    return path
