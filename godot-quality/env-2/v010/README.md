# env-2 Desert v010: the grey sky is the fog
Root cause of the flat grey/brown sky (v006 to v009): Godot treats the sky as infinitely far, and Environment.fog_sky_affect defaults to 1.0, so any distance fog paints the whole sky in the fog colour; sky_top/sky_horizon colours were never visible. Fix (runtime, shared): lighting.post `fog_sky_affect`, default 0.2 (schema, docs, test). Track data = v009 (blue zenith, warm horizon).
Not done: yellower sand (needs a per-env ground tint in the preset), rocks, scrub shape, hard tile edge on aerial horizon.
