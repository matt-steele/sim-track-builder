# env-2 Desert v007
Finding (built the v006 .stbg in the cloud): the horizon hills (class generic, albedo polish_horizon.png) render dark brown in a software render with the runtime's make_material, so they are not an albedo bug. The near-white is distance fog: fog colour was the fixed blue-grey [0.8,0.85,0.9] at density haze*0.001 plus aerial perspective 0.5, which washes hills at 1-3 km.
Changes: new `scenario.look.fog {color, density}` (overrides the haze-derived fog; lap.py + schema + test), sandy fog colour [0.86,0.72,0.55], haze 0.3, aerial perspective 0.5 -> 0.12, ambient 0.8 -> 1.2 (crushed mesa shadows), ssao 1.0.
Needs the exporter pass-through: stb-export copies look verbatim, so the new key is carried; the schema now lists it.
