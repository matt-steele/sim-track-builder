"""Library surface packs (T-44; FR-25, FR-9, NFR-5): every pack loads, ground sets share roles."""

import pytest

from stb_plus.core import decode_dds, load_pack
from stb_plus.library import LIBRARY_DIR, PACKS, load_catalogue

PACKS_DIR = LIBRARY_DIR / PACKS
GROUND_ROLES = {"grass", "scrub", "bare", "detailNormal"}
REGIONS = ("temperate", "mediterranean", "arid")


@pytest.mark.parametrize("folder", sorted(p for p in PACKS_DIR.iterdir() if p.is_dir()))
def test_each_library_pack_loads_cc0_with_its_sources_and_sizes(folder):
    pack = load_pack(folder)
    assert pack.licence == "CC0-1.0"
    assert "Poly Haven" in pack.licence_text
    for role, texture in pack.textures.items():
        image = decode_dds(texture.data)[0]
        side = 512 if role.endswith(("Normal", "detailNormal")) else 1024
        assert image.shape[:2] == (side, side), (folder.name, role)
        assert texture.tile_m > 0


@pytest.mark.parametrize("region", REGIONS)
def test_each_region_has_a_ground_set_with_the_terrain_roles(region):
    # The terrain stage maps layers by these role names (grass / scrub / bare).
    pack = load_pack(PACKS_DIR / f"surfaces_{region}")
    assert set(pack.textures) == GROUND_ROLES
    catalogue = load_catalogue()
    ground = catalogue.materials[f"ground_{region}"]
    assert ground in catalogue.for_region(region)
    assert {s.role for s in ground.samplers.values() if s.pack} == GROUND_ROLES


def test_every_detail_material_pairs_a_colour_with_its_own_normal():
    for material in load_catalogue().materials.values():
        detail = material.samplers.get("txDetail")
        if detail is not None and detail.pack:
            assert material.samplers["txNormalDetail"].role == f"{detail.role}Normal"
