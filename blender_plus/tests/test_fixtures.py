"""The contract fixtures load with the core readers (integration)."""

from pathlib import Path

import pytest

from stb_plus.core import BUILTIN_SURFACES, classify_mesh, load_package, open_source

FIXTURES = Path(__file__).resolve().parents[1] / "contract" / "fixtures" / "ac-export"


@pytest.mark.parametrize("name", ["cholla_ridge", "aurelia_cape", "aurelia_hillclimb"])
def test_fixture_packages_load_and_have_physics_meshes(name):
    package = load_package(open_source(FIXTURES / f"{name}_ac.zip"))
    assert package.track_id == name
    keys = tuple(s.values["KEY"] for s in package.surfaces) + BUILTIN_SURFACES
    roles = {
        classify_mesh(node.name, keys).role
        for model in package.models
        for node, _ in model.kn5.root.walk()
        if node.mesh is not None
    }
    assert {"physics", "marker"} <= roles
