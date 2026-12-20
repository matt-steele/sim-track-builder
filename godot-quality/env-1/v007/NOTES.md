# env-1 Temperate v007
Answers the v005 review: exposure -1.7 -> -1.4 EV; sun lower and warmer (time 15:30 -> 17:12, June at 47N, so about 25 degrees up with golden light); cloud 0.25 -> 0.3.
Grass: I rendered grass_blade.gdshader in software GL (xvfb, 4000 blades): blades draw correctly with root/tip gradient, so the missing verge blades are a data or LOD issue (grass maps absent or empty in the package, or tiers out of range), not the shader. Reviewer: does manifest.json have vegetation.grass, and are the density maps non-zero near the verge?
Not mine: tree white boxes (env-3), post fps cost (env-4). Still open for me: road albedo/runoff normal 4x4 and the road detail not applied.
