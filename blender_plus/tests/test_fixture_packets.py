"""The editor's packets (Cholla Ridge, Larkspur Downs): each document agrees with the pin
and with its AC export, and no packet carries an aerial photo (CLAUDE.md hard rule 5)."""

import hashlib
import json
import re
from pathlib import Path

import numpy as np
import pytest

from stb_plus.contract import load_pin, validate_document
from stb_plus.core import BUILTIN_SURFACES, classify_mesh, load_package, open_source

CONTRACT = Path(__file__).resolve().parents[1] / "contract"
FIXTURES = CONTRACT / "fixtures"
TRACKS = ("cholla_ridge", "larkspur_downs")
MARKER_TOLERANCE_M = 1e-3


@pytest.fixture(scope="module", params=TRACKS)
def track(request):
    return request.param


@pytest.fixture(scope="module")
def document(track):
    return json.loads((FIXTURES / track / f"{track}.stb-intermediate.json").read_text())


@pytest.fixture(scope="module")
def package(track):
    return load_package(open_source(FIXTURES / track / f"{track}_ac.zip"))


def test_the_document_passes_the_pinned_contract(document):
    assert validate_document(document, load_pin(CONTRACT)) == []


def test_physics_files_named_by_the_document_are_in_the_export(document, package):
    paths = {entry.path for entry in package.files}
    assert {document["physics"]["kn5"], document["physics"]["surfacesIni"]} <= paths


def test_our_physics_rule_agrees_with_the_documents_pattern(document, package):
    # The document's pattern is a superset (it cannot see physics ids or surfaces.ini),
    # so every mesh we call physics must match it.
    pattern = re.compile(document["physics"]["meshNamePattern"])
    keys = tuple(s.values["KEY"] for s in package.surfaces) + BUILTIN_SURFACES
    names = [n.name for m in package.models for n, _ in m.kn5.root.walk() if n.mesh is not None]
    physics = [name for name in names if classify_mesh(name, keys).role == "physics"]
    assert physics
    assert all(pattern.match(name) for name in physics)


def test_grid_slots_sit_on_the_kn5_dummies(document, package):
    dummies = {
        node.name: world[3, :3]
        for model in package.models
        for node, world in model.kn5.root.walk()
        if node.matrix is not None
    }
    for slot in document["grid"]["slots"]:
        assert np.allclose(slot["p"], dummies[slot["name"]], atol=MARKER_TOLERANCE_M)


def test_lap_length_matches_the_samples(document):
    samples = document["centreline"]["samples"]
    gap = np.linalg.norm(np.subtract(samples[0]["p"], samples[-1]["p"]))
    assert samples[-1]["s"] + gap == pytest.approx(document["meta"]["lapLengthM"], abs=0.05)


def test_packet_files_match_their_checksums(track):
    lines = (FIXTURES / track / "SHA256SUMS").read_text().split("\n")
    sums = dict(reversed(line.split()) for line in lines if line.strip())
    assert f"{track}_ac.zip" in sums
    for name, digest in sums.items():
        assert hashlib.sha256((FIXTURES / track / name).read_bytes()).hexdigest() == digest, name


def test_no_packet_carries_an_aerial_photo(track, document):
    # CLAUDE.md hard rule 5: the Cholla approval file's photo never enters the repository.
    # The document may name it (`aerialPhoto` is metadata for a transient build input);
    # the image itself, an embedded asset or a photo ground may not be committed.
    save = json.loads((FIXTURES / track / f"{track}.stbtrack").read_text())
    assert "data" not in document.get("aerialPhoto", {})
    assert save["assets"] == {}
    assert "background" not in save["scenario"]
    assert save["scenario"].get("groundMaterial") != "site_photo"
    assert not list((FIXTURES / track).glob("*.png"))


def test_the_cholla_heightmap_sidecar_has_the_declared_grid():
    path = FIXTURES / "cholla_ridge" / "cholla_ridge.stb-intermediate.json"
    document = json.loads(path.read_text())
    heightmap = document["terrain"]["heightmap"]
    heights = np.fromfile(FIXTURES / "cholla_ridge" / heightmap["file"], dtype="<f4")
    assert heights.size == heightmap["cols"] * heightmap["rows"]
    assert np.isfinite(heights).all()
