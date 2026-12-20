# env-1 Temperate v009: fps and grade
fps: volumetric fog off (the likely cost: density 0.004 was the biggest GPU item), SSAO 1.6 -> 1.0 at 1 m, glow 0.25 -> 0.2, shadows 120 -> 80 m. If the 1% lows are still low, next cuts are ssao_quality and aerial fog.
Grade: sun_energy 0.9 -> 1.4, ambient_energy 0.4 -> 0.9 (sky fill for the blue-black shadows), saturation 1.1, sun 16:18 (higher than v007's 17:12 so it is warm without going navy).
Reviewer: compare fps per bookmark against v007 first (92/48 at line_40). The 300 m shadow stripe probably is the cascade edge; with 80 m shadows it should move in or vanish, please say. Grass: manifest has grass_v0 instance chunks (not vegetation.grass), so groundLook/grass look do not apply to them. That's env-4's instance LOD lane; I have not changed it.
