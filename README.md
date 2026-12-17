# stb-blender_plus

The Blender polish stage for [Sim Track Builder](https://github.com/matt-steele/sim-track-builder) exports: it takes a track the editor exported (an intermediate JSON document plus the AC1 package) and upgrades its look in Blender (road, kerbs, barriers, terrain, scatter, materials, baked lighting). The output loads in **Formula Libre** and in **Assetto Corsa 1**, with an optional Custom Shaders Patch overlay. The editor's physics meshes pass through unchanged.

Status: foundation. The core readers and the contract checks exist; the Blender stage is next. See `docs/BRIEF.md` for the plan.

## Set up

```sh
python -m pip install -e ".[dev]"     # Python 3.11+, see .python-version
scripts/check-all.sh                  # every CI gate
```

## Use

```sh
stb-plus validate contract/examples/example-minimal.json
stb-plus inspect contract/fixtures/ac-export/cholla_ridge_ac.zip
```

## How it relates to Sim Track Builder

The two projects share only a contract: the versioned intermediate schema, the AC1 files and sample exports, kept in `contract/`. The schema there is a draft pinned by hash until it is published upstream; this repository never edits it. Details in `docs/SCOPE-RULES.md`.

## Licence

Proprietary, all rights reserved; see `LICENSE`. Third-party components: `THIRD_PARTY_NOTICES.md`.
