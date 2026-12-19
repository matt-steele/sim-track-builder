"""The species command: every region's vegetation, plus the grass blade, as one library."""

from __future__ import annotations

from pathlib import Path

from stb_plus.scatter import load_regions, load_scatter_pack
from stb_plus.scatter.region import Regions
from stb_plus.species.atlas import AtlasSpec
from stb_plus.species.chain import Species, blade_species, region_species
from stb_plus.species.library import RECORD_FILE, write_library


def library_species(regions: Regions) -> list[Species]:
    """The grass blade and each registered pack's vegetation species, under its region's name."""
    found = [blade_species()]
    for folder, region in regions.packs:
        found += region_species(load_scatter_pack(folder), region.name)
    return found


def build_library(out: Path, spec: AtlasSpec, regions: Regions | None = None) -> list[Species]:
    """Writes the species library of `regions` (default: the registry) into `out`.

    Returns the species written. Raises ValueError when `out` already holds a record
    (a library is rebuilt in a new folder, never merged into an old one).
    """
    if (out / RECORD_FILE).exists():
        raise ValueError(f"{out} already holds a species library; choose a new folder")
    species = library_species(regions or load_regions())
    write_library(species, out, spec)
    return species
