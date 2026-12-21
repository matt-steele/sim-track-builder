"""Reader for AC1 `.kn5` model files (version 6), with no Blender dependency.

The layout follows sim-track-builder's `claude_log/archive/AC1_FORMAT_NOTES.md`: a header,
textures, materials, then a depth-first node tree. Every node keeps the exact bytes
of its own record (`Node.raw`), so a writer can pass physics meshes through
byte-for-byte without re-encoding them.
"""

from __future__ import annotations

from collections.abc import Iterator
from dataclasses import dataclass, field

import numpy as np

from stb_plus.core.binary import FormatError, Reader

MAGIC = b"sc6969"
"""The first six bytes of every `.kn5` file."""
SUPPORTED_VERSION = 6
"""The kn5 version sim-track-builder writes and this reader understands."""
EXTRA_HEADER_FROM_VERSION = 6
"""Versions from this one carry one extra int32 after the version."""
NODE_DUMMY, NODE_MESH = 1, 2
"""Node record types read here: transform and static mesh (skinned meshes, type 3, are refused)."""
VERTEX_FLOATS = 11
"""Floats per static-mesh vertex: position 3, normal 3, uv 2, tangent 3."""
PROPERTY_EXTRA_BYTES = 36
"""Bytes after each material property's float value (vec2, vec3, vec4)."""
MAX_ITEMS = 1 << 22
"""Upper bound on any count, to fail fast on a misaligned read."""
MAX_DEPTH = 64
"""Deepest node nesting accepted, so a crafted file cannot exhaust the stack."""


@dataclass(frozen=True)
class Texture:
    """One embedded texture (a DDS or PNG file)."""

    kind: int
    name: str
    data: bytes


@dataclass(frozen=True)
class Material:
    """One material: shader, flags, float properties and texture samplers."""

    name: str
    shader: str
    blend_mode: int
    alpha_tested: bool
    depth_mode: int
    properties: dict[str, float]
    samplers: dict[str, str]
    property_tails: dict[str, bytes] = field(default_factory=dict, repr=False)
    """Each property's 36 bytes after its float (vec2, vec3, vec4); zeros when absent."""
    sampler_slots: dict[str, int] = field(default_factory=dict)
    """Each sampler's slot number; its position in `samplers` when absent."""


@dataclass(frozen=True)
class Mesh:
    """The payload of a static mesh node."""

    cast_shadows: bool
    visible: bool
    transparent: bool
    vertices: np.ndarray = field(repr=False)
    indices: np.ndarray = field(repr=False)
    material_id: int
    layer: int
    lod_in: float
    lod_out: float
    sphere: tuple[float, float, float, float]
    renderable: bool

    @property
    def positions(self) -> np.ndarray:
        """Vertex positions, shape (n, 3), in the node's local space."""
        return self.vertices[:, 0:3]


@dataclass(frozen=True)
class Node:
    """One node of the tree; `raw` is its own record, without its children.

    Nodes read from a file carry `raw`; nodes built in code leave it empty.
    """

    kind: int
    name: str
    active: bool
    raw: bytes = field(default=b"", repr=False)
    matrix: np.ndarray | None = field(default=None, repr=False)
    mesh: Mesh | None = None
    children: tuple[Node, ...] = ()

    def walk(self, parent: np.ndarray | None = None) -> Iterator[tuple[Node, np.ndarray]]:
        """Yields (node, world matrix) depth first; matrices are row-vector 4x4."""
        # Compose this node's transform onto its parent's (row vectors: local @ parent).
        world = parent if parent is not None else np.identity(4)
        if self.matrix is not None:
            world = self.matrix @ world
        yield self, world
        for child in self.children:
            yield from child.walk(world)


@dataclass(frozen=True)
class Kn5:
    """A whole `.kn5` file."""

    version: int
    extra: int | None
    textures: tuple[Texture, ...]
    materials: tuple[Material, ...]
    root: Node


def read_kn5(data: bytes) -> Kn5:
    """Parses a `.kn5` file from its bytes.

    Raises FormatError on a wrong magic, an unsupported version, a skinned mesh,
    a damaged record or bytes left over after the node tree.
    """
    # Step 1: header.
    reader = Reader(data)
    if reader.take(len(MAGIC)) != MAGIC:
        raise FormatError("not a kn5 file (bad magic)")
    version = reader.i32()
    if version != SUPPORTED_VERSION:
        raise FormatError(f"kn5 version {version} is not supported")
    extra = reader.i32() if version >= EXTRA_HEADER_FROM_VERSION else None
    # Step 2: textures and materials, then the node tree.
    textures = tuple(_texture(reader) for _ in range(reader.count(MAX_ITEMS)))
    materials = tuple(_material(reader) for _ in range(reader.count(MAX_ITEMS)))
    root = _node(reader)
    # Step 3: a valid file ends exactly where the tree does.
    if reader.remaining():
        raise FormatError(f"{reader.remaining()} bytes left after the node tree")
    return Kn5(version, extra, textures, materials, root)


def _texture(reader: Reader) -> Texture:
    """Reads one texture record."""
    kind = reader.i32()
    name = reader.string()
    size = reader.count(reader.remaining())
    return Texture(kind, name, reader.take(size))


def _material(reader: Reader) -> Material:
    """Reads one material record."""
    # Name, shader and flags come first.
    name, shader = reader.string(), reader.string()
    blend_mode, alpha_tested = reader.u8(), bool(reader.u8())
    depth_mode = reader.i32()
    # Float properties, each followed by unused vector slots.
    properties, tails = {}, {}
    for _ in range(reader.count(MAX_ITEMS)):
        key = reader.string()
        properties[key] = reader.f32()
        tails[key] = reader.take(PROPERTY_EXTRA_BYTES)
    # Samplers: name, slot and texture name.
    samplers, slots = {}, {}
    for _ in range(reader.count(MAX_ITEMS)):
        sampler = reader.string()
        slots[sampler] = reader.i32()
        samplers[sampler] = reader.string()
    return Material(
        name, shader, blend_mode, alpha_tested, depth_mode, properties, samplers, tails, slots
    )


def _node(reader: Reader, depth: int = 0) -> Node:
    """Reads a node record at nesting `depth` and, recursively, its children."""
    # Step 1: the common head, after refusing runaway nesting.
    if depth > MAX_DEPTH:
        raise FormatError(f"node tree deeper than {MAX_DEPTH}")
    start = reader.offset
    kind = reader.i32()
    name = reader.string()
    child_count = reader.count(MAX_ITEMS)
    active = bool(reader.u8())
    # Step 2: the payload for this node type.
    matrix, mesh = None, None
    if kind == NODE_DUMMY:
        matrix = reader.array("f4", (4, 4)).astype(np.float64)
    elif kind == NODE_MESH:
        mesh = _mesh(reader)
    else:
        raise FormatError(f"node {name!r} has unsupported type {kind}")
    raw = reader.data[start : reader.offset]
    # Step 3: children follow their parent's record.
    children = tuple(_node(reader, depth + 1) for _ in range(child_count))
    return Node(kind, name, active, raw, matrix, mesh, children)


def _mesh(reader: Reader) -> Mesh:
    """Reads a static mesh payload."""
    shadows, visible, transparent = (bool(b) for b in reader.unpack("BBB"))
    vertices = reader.array("f4", (reader.count(MAX_ITEMS), VERTEX_FLOATS))
    indices = reader.array("u2", (reader.count(MAX_ITEMS),))
    material_id, layer = reader.i32(), reader.i32()
    lod_in, lod_out = reader.f32(), reader.f32()
    sphere = reader.unpack("ffff")
    renderable = bool(reader.u8())
    return Mesh(
        shadows,
        visible,
        transparent,
        vertices,
        indices,
        material_id,
        layer,
        lod_in,
        lod_out,
        sphere,
        renderable,
    )
