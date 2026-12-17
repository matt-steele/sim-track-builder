"""The Cholla Ridge revision 2 packet: its document agrees with the pin and its AC export."""

import hashlib
import json
import re
from pathlib import Path

import numpy as np
import pytest

from stb_plus.contract import load_pin, validate_document
from stb_plus.core import BUILTIN_SURFACES, classify_mesh, load_package, open_source

CONTRACT = Path(__file__).resolve().parents[1] / "contract"
PACKET = CONTRACT / "fixtures" / "cholla_ridge_r2"
MARKER_TOLERANCE_M = 1e-3


@pytest.fixture(scope="module")
def document():
    return json.loads((PACKET / "cholla_ridge.stb-intermediate.json").read_text())


@pytest.fixture(scope="module")
def package():
    return load_package(open_source(PACKET / "cholla_ridge_ac.zip"))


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


def test_packet_files_match_their_checksums():
    lines = (PACKET / "SHA256SUMS").read_text().split("\n")
    sums = dict(reversed(line.split()) for line in lines if line.strip())
    for name, digest in sums.items():
        assert hashlib.sha256((PACKET / name).read_bytes()).hexdigest() == digest, name


def test_terrain_heightmap_sidecar_has_the_declared_grid(document):
    heightmap = document["terrain"]["heightmap"]
    heights = np.fromfile(PACKET / heightmap["file"], dtype="<f4")
    assert heights.size == heightmap["cols"] * heightmap["rows"]
    assert np.isfinite(heights).all()
