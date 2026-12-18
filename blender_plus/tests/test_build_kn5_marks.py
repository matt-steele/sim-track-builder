"""The editor's marks against the painted road (Painted lines slice, T-56; FR-12, FR-22).

On-road MARKS triangles are hidden (the road paints them), off-road ones are kept.
"""

from dataclasses import replace

import numpy as np
import pytest

from builders import (
    DummySpec,
    MeshSpec,
    kn5_bytes,
    package_files,
    sample_tree,
    translation,
    write_folder,
)
from stb_plus.build import prepare, road_grid
from stb_plus.build.kn5_export import PolishedModel
from stb_plus.build.kn5_marks import (
    MARKS_GROUP,
    MarksSplit,
    is_marks,
    kept_node,
    marks_split,
    on_road,
    with_marks,
)
from stb_plus.build.markings import road_frame
from stb_plus.build.plan import painted_visuals
from stb_plus.core import BUILTIN_SURFACES, load_package, read_kn5
from stb_plus.core.source import FolderSource
from test_build_kn5_export import _document

# The demo road runs x 1 to 7 along z = 5, 4 m wide: right edge z = 7, left edge z = 3.
EDGE_LINE = [[2, 0.01, 6.9], [5, 0.01, 6.9], [5, 0.01, 6.98]]
PIT_MARK = [[2, 0.0, 9.0], [5, 0.0, 9.0], [5, 0.0, 9.5]]


def marks_package(tmp_path):
    """The demo package with MARKS2 (one triangle on the road edge, one off it) and MARKS1 (off)."""
    files = package_files()
    tree = sample_tree()
    tree.children.append(MeshSpec("MARKS2", EDGE_LINE + PIT_MARK, [0, 1, 2, 3, 4, 5]))
    tree.children.append(MeshSpec("MARKS1", PIT_MARK, [0, 1, 2]))
    files["demo.kn5"] = kn5_bytes(tree)
    return load_package(FolderSource(write_folder(tmp_path / "demo", files)))


def test_is_marks_needs_the_word_and_a_visual_name():
    keys = ("ROAD", "MARKS", *BUILTIN_SURFACES)
    assert is_marks("MARKS2", keys)
    assert not is_marks("1MARKS0", keys)  # a physics surface named MARKS
    assert not is_marks("TREES_1", keys)


def test_on_road_needs_the_width_and_the_height():
    frame = road_frame(road_grid(_document()))
    points = np.array([[3, 0.3, 5], [3, 0.3, 6.99], [3, 0.3, 8], [3, 3.0, 5], [20, 0.3, 5]])
    assert on_road(frame, points).tolist() == [True, True, False, False, False]


def test_marks_split_hides_only_marks_on_the_road_and_keeps_their_rest(tmp_path):
    package = marks_package(tmp_path)
    split = marks_split(package, prepare(_document(), package).grid)
    assert split.hidden == ("MARKS2",)
    (kept,) = split.kept
    assert kept.file == "demo.kn5"
    assert kept.node.name == "polish_marks_2"
    assert len(kept.node.mesh.indices) == 3
    assert np.allclose(kept.node.mesh.positions, PIT_MARK)


def test_marks_split_leaves_placed_marks_alone(tmp_path):
    files = package_files()
    tree = sample_tree()
    marks = MeshSpec("MARKS2", EDGE_LINE, [0, 1, 2])
    tree.children.append(DummySpec("moved", translation(0.0, 0.0, 0.01), [marks]))
    files["demo.kn5"] = kn5_bytes(tree)
    package = load_package(FolderSource(write_folder(tmp_path / "demo", files)))
    assert marks_split(package, prepare(_document(), package).grid).hidden == ()


def test_kept_node_reindexes_the_kept_vertices():
    root = read_kn5(kn5_bytes(sample_tree())).root
    quad = root.children[0]
    kept = kept_node(replace(quad, name="MARKS7"), np.array([[0, 2, 3]]))
    assert kept.name == "polish_marks_7"
    assert kept.mesh.indices.tolist() == [0, 1, 2]
    assert np.allclose(kept.mesh.positions, quad.mesh.positions[[0, 2, 3]])
    with pytest.raises(ValueError, match="not a mesh"):
        kept_node(root, np.array([[0, 1, 2]]))


def test_with_marks_hides_and_adds_the_kept_group(tmp_path):
    package = marks_package(tmp_path)
    split = marks_split(package, prepare(_document(), package).grid)
    models = [PolishedModel(m.file, m.kn5) for m in package.models]
    assert with_marks(models, None) is models
    assert with_marks(models, MarksSplit((), ())) is models
    (out,) = with_marks(models, split)
    nodes = {n.name: n for n, _ in out.kn5.root.walk()}
    assert not nodes["MARKS2"].mesh.visible
    assert nodes["MARKS1"].mesh.visible
    group = out.kn5.root.children[-1]
    assert group.name == MARKS_GROUP
    assert [c.name for c in group.children] == ["polish_marks_2"]


def test_painted_visuals_swap_hidden_marks_for_their_kept_part(tmp_path):
    package = marks_package(tmp_path)
    plan = prepare(_document(), package)
    names = [v.name for v in plan.visual]
    assert "MARKS2" not in names
    assert {"MARKS1", "polish_marks_2", "TREES_0"} <= set(names)
    assert plan.marks is not None
    assert plan.markings is not None
    assert painted_visuals(plan.visual, MarksSplit((), ())) == plan.visual
