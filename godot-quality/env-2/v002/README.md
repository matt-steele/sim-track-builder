# env-2 Desert v002 (from v001 + review)
Data-only changes (no code yet): terrain relief 3 -> 10 m, roughness 0.65, feature 55 m (strata/ridges, less smeared flatness); sun 16:48 -> 17:30 (longer shadows, warmer light), cloud 0.2, haze 0.18 (aerial perspective); tree bands all shrub, density x1.4 (desert scrub, no pine/broadleaf).
Please view with exposure x0.25 until the common fix lands, and report whether scrub/rocks now show class colours.
## Code asks (next versions, on overnight/env-2)
1. Road: tarmac-wear shader (macro variation, tyre-rubber racing line, cracks, sand drift at edges) to replace flat grey + repeating speckle.
2. Terrain: triplanar rock strata + slope blend, distance-detail so far terrain isn't smeared.
3. Desert scrub/grass wind shader, dust haze tint via preset json.
