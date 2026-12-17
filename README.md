# stb-blender_plus

The Blender polish stage for [Sim Track Builder](https://github.com/matt-steele/sim-track-builder) exports: it takes a track the editor exported (an intermediate JSON document plus the AC1 package) and upgrades its look in Blender (road, kerbs, barriers, terrain, scatter, materials, baked lighting). The output loads in **Formula Libre** and in **Assetto Corsa 1**, with an optional Custom Shaders Patch overlay. The editor's physics meshes pass through unchanged.

Status: first slice. Cholla Ridge builds into a `.blend` in headless Blender 5.2 LTS. The visual road is rebuilt from the centreline and conformed to the physics road, physics meshes come through unchanged (hash and vertex checked), the road gets a procedural asphalt and baked AO. The polished AC package (the editor's kn5 with the new road in it and the old road hidden by its render flags) is written by this project's own kn5 writer and checked after writing. In the kn5 the road uses a stock AC shader with a CC0 asphalt (Poly Haven, licence in `LICENSES/`) over the AO baked in Blender, all encoded by this project's DDS encoder. What is still open is in `docs/KN5-GAPS.md`. The plan is in `docs/BRIEF.md`.

## Set up

```sh
python -m pip install -e ".[dev]"     # Python 3.11+, see .python-version
scripts/check-all.sh                  # every CI gate
```

## Build a track in Blender (the Track Polish panel)

```sh
scripts/blender/ui.sh [path/to/<track>.stb-intermediate.json]     # Windows: scripts\blender\ui.bat
```

Blender opens with the **Track Polish** tab in the 3D view's sidebar (N key):

1. **Editor export**: pick the editor's document; the AC package beside it (`<track>_ac.zip`) and the output (`polished/<track>.blend`) fill in. Terrain data (an `stb-plus ingest` artefact) is optional.
2. **Choices**: the region (scatter and ground pack), the painted run-off bands, the Low/Medium/High preset, and which stages to build (terrain, kerbs and barriers, run-off, rocks and plants, props, the AO bake). "From the track" leaves a pick to the track's tags and land cover, as the command line does.
3. **Build**: the scene fills stage by stage, each step ticked off with its time; a failure stops the build and says why in the panel. Look around, then **Export to AC** writes the package beside the `.blend` and checks it.

The panel runs the same steps as `scripts/blender/build.sh`, so the same choices give the same package byte for byte; "Copy" puts that command line on the clipboard. Every choice is also a command-line option of `build.sh` and `stb-plus export`: `--region`, `--bands`, `--preset`, `--skip terrain,props,...`.

## Use

```sh
stb-plus validate contract/examples/example-minimal.json
stb-plus inspect contract/fixtures/ac-export/cholla_ridge_ac.zip
stb-plus export contract/fixtures/cholla_ridge/cholla_ridge.stb-intermediate.json \
  contract/fixtures/cholla_ridge/cholla_ridge_ac.zip out/
stb-plus compat out/cholla_ridge        # check a package against profiles/ (AC1, Formula Libre)
scripts/blender/build.sh \
  contract/fixtures/cholla_ridge/cholla_ridge.stb-intermediate.json \
  contract/fixtures/cholla_ridge/cholla_ridge_ac.zip out/cholla_ridge.blend
stb-plus ingest contract/fixtures/cholla_ridge/cholla_ridge.stb-intermediate.json
```

`stb-plus ingest` reads open heights (Copernicus DEM GLO-30) and land cover (ESA WorldCover 2021) round a track's real place, over the network, and caches the result in `.cache/ingest/` under a hash of its inputs. Both datasets ask for credit; the command prints their credit lines and the artefact's `ingest.json` keeps them. The live test is opt-in: `STB_PLUS_LIVE_INGEST=1 python -m pytest tests/test_ingest_live.py`.

CI uploads two artifacts from every run of the Blender build job: `cholla-ridge-ac` (the AC package, the `cholla_ridge/` folder ready to drop into AC's `content/tracks/`) and `cholla-ridge-blend` (the `.blend` and its report).

## How it relates to Sim Track Builder

The two projects share only a contract: the versioned intermediate schema, the AC1 files and sample exports, kept in `contract/`. The schema there is a draft pinned by hash until it is published upstream; this repository never edits it. Details in `docs/SCOPE-RULES.md`.

## Licence

Proprietary, all rights reserved; see `LICENSE`. Third-party components: `THIRD_PARTY_NOTICES.md`.
