# env-3 Forest v007 (answers the v006 review)
Merged common (road detail fix, density_map fix, shadow rule). Code in godot/ equals common; package loads headlessly.
- fps: new rule on common: only instance meshes 2 m or taller cast shadows, so shrubs, grass clumps and rocks no longer add shadow cost. Sun energy raised to 1.25 to keep the light strong; understory now 30 m deep at 450 per ha but cheap (no shadows).
- Aerial view fog: look.fog density 0.0016 (was 0.004), aerial perspective 0.3 (was 0.6), warm cream fog colour (0.74, 0.78, 0.68) instead of teal. A 500 m view keeps about 45% of the scene instead of 13%.
- Light: sun 1.25, warmer sun colour, lighter cream horizon.
- Ground: stronger groundLook patches (0.45) and mottle (0.3) for needle-litter variation (preset.json, paste into the intermediate).
- Road: needs a re-export on the new common (a16b14c).
Still open: real needle-litter ground texture (a terrain material/detail layer), terrain edge rectangle, sun disc.
