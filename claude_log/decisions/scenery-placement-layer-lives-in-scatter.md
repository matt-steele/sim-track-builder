# Scenery: placement layer lives in scatter

- **2026-12-19: The placement layer (instance sets, grass maps, STBP and PNG writers) lives in the scatter category, and build_scatter makes the kn5 meshes from it.** Alternatives: a new placement package that scatter calls (import cycle: scatter's own build would import it, it imports scatter); making the handoff writer place again (two placements could disagree). Why: placement already runs once in scatter; the layer is its result, so one run feeds both writers and kn5 output stays byte-identical.
