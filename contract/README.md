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

When STB publishes the schema and its `stb-export intermediate` output, replace the schema folder with the published version, update `PIN.json` and add each fixture's emitted document beside its zip.
