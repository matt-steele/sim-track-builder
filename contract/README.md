# Contract with Sim Track Builder

Everything that crosses the line between the editor and this project. Nothing here is edited to make code work (see `docs/SCOPE-RULES.md`).

| Path | What it is |
| --- | --- |
| `PIN.json` | The schema version in use, its path and SHA-256. `tests/test_contract.py` fails if the file differs. |
| `schema/stb-intermediate/0.1.0/schema.json` | Draft schema from the brief pack (written against STB `08b5e09`). Not published upstream yet. |
| `schema/README.md` | Notes on the draft and its open questions. |
| `examples/example-minimal.json` | Illustrative document; valid against the schema. |
| `fixtures/stbtrack/` | Photo-free source tracks: Cholla Ridge (the repo's photo-free test fixture), Aurelia cape, Aurelia hillclimb. |
| `fixtures/ac-export/` | The same tracks as AC export zips, made by STB at `08b5e09` (files at the zip root). |
| `fixtures/cholla_ridge_r2/` | Cholla Ridge revision 2 (STB `d06b9fd`): the first real intermediate document (`cholla_ridge.stb-intermediate.json`, made by a throwaway probe of `stb-core`, not a shipped exporter), its AC export zip and the photo-free `.stbtrack` (aerial removed, ground `scrub`). `PACKET.md` is the producer's note: conventions (x east, z south, `side` to the left, `profile` columns) and what the Blender side should do. `terrain_heights_f32le.bin` is the heightmap sidecar (160 x 153 float32, little-endian) and `SHA256SUMS` covers the packet's files. |

When STB publishes the schema and its `stb-export intermediate` output, replace the schema folder with the published version, update `PIN.json` and add each fixture's emitted document beside its zip.
