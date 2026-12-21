# Terrain: hills cast shadows in AC

- **2026-12-19: **Terrain sector meshes cast shadows.** Alternatives: leave off and flag only the hill-side sectors; make the road cast too. Why: AC's shadow map holds only casting meshes, so non-casting terrain cannot occlude trees on a ridge; sunlight leaks through. Road stays off to avoid self-shadow acne; revisit if AC shows acne on the terrain.
- **2026-12-19: **Grass land and grass areas cast shadows too.** Alternatives: make every ground mesh cast; only terrain. Why: the visible hill is the Rust land mesh, not polish_terrain; flat asphalt, gravel and sand stay off to avoid acne.
