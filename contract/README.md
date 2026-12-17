# Contract with Sim Track Builder

Everything that crosses the line between the editor and this project. Nothing here is edited to make code work (see `docs/SCOPE-RULES.md`).

| Path | What it is |
| --- | --- |
| `PIN.json` | The schema version in use, its path and SHA-256. `tests/test_contract.py` fails if the file differs. |
| `schema/stb-intermediate/0.1.3/schema.json` | The pinned schema: byte copy of the version Sim Track Builder publishes at `docs/schema/stb-intermediate/0.1.3/` (its Blender Toolkit export writes it). |
| `schema/stb-intermediate/0.1.0/schema.json` | The draft from the brief pack, kept as upstream keeps it. Not pinned. |
| `schema/README.md` | Notes on the draft and its open questions. |
| `examples/example-minimal.json` | Illustrative document; valid against the schema. |
| `fixtures/stbtrack/` | Photo-free source tracks: Cholla Ridge (the repo's photo-free test fixture), Aurelia cape, Aurelia hillclimb. |
| `fixtures/ac-export/` | The same tracks as AC export zips, made by STB at `08b5e09` (files at the zip root). |
| `fixtures/cholla_ridge/` | Cholla Ridge (desert), the editor's 17 Dec Blender Toolkit export made photo-free: the approval save with its aerial removed and ground `scrub`, exported again with `stb-export blender` at STB `c99bce9`. Document, AC zip, `.stbtrack`, heights sidecar (`terrain_heights_f32le.bin`), the exporter's README and `SHA256SUMS`. |
| `fixtures/larkspur_downs/` | Larkspur Downs (green, wooded, 28 tree bands, no heightmap), the editor's export as Matt sent it (no aerial). Same files less the sidecar. |

When STB publishes a new schema version, add its folder beside the others, update `PIN.json` and re-export each fixture with the matching `stb-export blender`. No packet may carry the Cholla aerial photo or anything made from it (`tests/test_fixture_packets.py`).
