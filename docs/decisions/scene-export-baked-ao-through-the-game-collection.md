# Scene export: baked AO through the Game collection

- **2026-12-18: The baked proof runs on every fixture and takes its AO from the reopened .blend.** Alternatives: one fixture only (half the ~13 min of CI time, but a fixture-specific proof breaks the universality rule), or the bake's in-memory array (would not prove the saved scene holds what was exported). Reversible: drop a fixture from the parametrisation if CI time matters more.
