# Third-party notices

Components this project depends on, and their licences. Update this file in the same PR that adds or removes a dependency.

| Component | Use | Licence |
| --- | --- | --- |
| [NumPy](https://numpy.org) | Arrays in the core library (also bundled with Blender) | BSD-3-Clause |
| [jsonschema](https://github.com/python-jsonschema/jsonschema) | Contract validation outside Blender (CLI, tests, CI) | MIT |
| [Blender](https://www.blender.org) | Runs the Blender layer; not bundled | GPL-2.0-or-later |

## Assets

Style packs live in `assets/packs/<pack>/`, each with its licence file and a `pack.json` naming the source, author and checksum of every texture. `scripts/checks/licences.py` (a CI gate) refuses a pack whose licence is not CC0 or similar, or that ships an unlisted or changed file. The export copies each pack's licence into the package (`LICENSES/`).

| Pack | Contents | Source | Licence |
| --- | --- | --- | --- |
| `tier1_asphalt` | "Asphalt Track" colour and normal maps, 1024 x 1024 DDS | [Poly Haven](https://polyhaven.com/a/asphalt_track), by Dimitrios Savva | CC0-1.0 |

Reference photos in `assets/reference/` are CC0 photos from [Poly Haven](https://polyhaven.com) (or own work), each credited with its source and author in `assets/reference/manifest.json` and checked by `scripts/checks/reference.py`. They are look-development reference only and are never packed into a track.

Development-only tools (pytest, pytest-cov, coverage, ruff, mypy) are not shipped. `scripts/assets/build_reference.py` uses [Pillow](https://python-pillow.org) (MIT-CMU) when it is run by hand; it is not a dependency.
