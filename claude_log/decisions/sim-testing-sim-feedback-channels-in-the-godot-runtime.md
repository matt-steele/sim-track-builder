# Sim testing: sim feedback channels in the Godot runtime

- **2026-12-21: Feedback code lives in stb-stbg as the module feedback, engine-free, not in a new crate or in stb-godot.** Alternatives: new stb-feedback crate; code in the gdext bridge. Why: it reuses RoadSampler and Surface directly, needs no new workspace wiring or CI discovery, and the bridge stays a type converter.
- **2026-12-21: Rubber, wear and dust come from per-class traits on top of the manifest's friction and rolling resistance; no format change.** Alternatives: add rubber and wear fields to manifest Surface (0.4.0). Why: STBG-19 needed no new data, class traits are enough for now, and a format bump can follow if Matt wants per-surface tuning.
- **2026-12-21: Wind is a power-law shear profile with seeded value-noise gusts that travel downwind.** Alternatives: recorded wind data; Perlin noise in 3D. Why: deterministic for replays, no assets, cheap per sample.
