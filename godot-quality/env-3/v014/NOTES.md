# env-3 Forest v014
- Aerial sheet: the ground shader's horizon fade (strength 0.92 default) turned the far terrain into a pale sheet from altitude. look.ground.horizon_strength 0.5 (cloud render: relief and track visible), fog density 0.0003.
- Perf bisect, one variable: ssao_intensity 0 (SSAO off). Everything else equals v013, so any fly-through change (v013 135) is SSAO. If no change next: ground shader class on terrain, then foliage shadows.
- horizon_start_m / horizon_end_m are shader uniforms but the manifest Ground struct does not carry them yet; add if needed.
