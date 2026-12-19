# Scenery: Decor items stay Structure items

- **2026-12-19: A decor item is the existing Structure type with new kinds, origin, locked and face, saved under a decor field that also reads the old structures field.** Alternatives: a new DecorItem type with a migration pass (touches about 30 files for no behaviour change; every stand-in so far is a box with a transform). Why: smallest safe change; the type can be renamed later.
