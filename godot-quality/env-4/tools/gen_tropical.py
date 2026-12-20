"""Generates the Tropical environment track (env-4) as a .stbtrack. Usage: gen_tropical.py <out.stbtrack>"""
import json, sys

W = 13.0  # road width, metres
# (kind, value, direction) value = length m for straights, turnDeg for corners
LAYOUT = [("s", 520, None), ("c", 90, "right"), ("s", 90, None), ("c", 70, "left"),
          ("c", 120, "right"), ("s", 210, None), ("c", 90, "right"), ("s", 140, None),
          ("c", 80, "left"), ("s", 60, None), ("c", 100, "right"), ("s", 180, None),
          ("c", 60, "right"),
          # closing run found by the editor's auto-close (corner, straight, corner); file tightness 0.75
          ("c", 68.26890626959923, "left", 0.75), ("s", 61.96926573177751, None),
          ("c", 118.26890626959928, "right", 0.75)]

els = []
for i, (k, v, d, *tight) in enumerate(LAYOUT, 1):
    if k == "s":
        els.append({"id": f"e{i}", "kind": "straight", "lengthM": float(v), "widthM": W})
    else:
        els.append({"id": f"e{i}", "kind": "corner", "direction": d, "turnDeg": float(v), "tightness": tight[0] if tight else 0.0,
                    "apexType": "single", "radiusChange": 0.0, "widthChange": 0.0, "widthM": W})
ids = [e["id"] for e in els]

def band(n, side, a, b, frm, depth, mix, dens, seed):
    return {"id": f"t{n}", "side": side, "start": {"element": a, "fraction": 0.0}, "end": {"element": b, "fraction": 1.0},
            "fromRoadM": frm, "depthM": depth, "clearM": 10.0, "densityPerHa": dens, "heightScale": 1.25,
            "minSpacingM": 3.5, "mix": mix, "seed": seed}

doc = {"format": "stb-file", "kind": "track", "name": "tropical_coast", "version": 1, "createdAt": "2026-12-20T05:30:00.000Z",
       "assets": {}, "scenario": {
    "format": "stb-track", "version": 2,
    "track": {"closed": True, "elements": els, "start": {"heading": 0.0, "x": 0.0, "y": 0.0}},
    "sky": {"cloudCover": 0.45, "date": {"day": 21, "month": 3, "year": 2026}, "haze": 0.35,
            "location": {"latitudeDeg": 4.2, "longitudeDeg": 114.6}, "northDeg": 0.0, "timeH": 16.5,
            "utcOffsetH": 8.0, "weather": "scatteredCloud"},
    "terrainRelief": {"featureM": 260.0, "heightM": 38.0, "roughness": 0.6, "seed": 77},
    "trackDetails": {"author": "Sim Track Builder overnight", "city": "Pulau Rimba", "country": "Tropical coast",
                     "description": "An original jungle-coast circuit: palms, dense rainforest walls, red-earth verges.",
                     "displayName": "Tropical Coast Circuit", "exportId": "tropical_coast", "noBoundaryWall": False,
                     "tags": ["circuit", "tropical", "jungle", "coastal", "original"], "version": "1.0"},
    "treeBands": [band(n + 1, s, ids[a], ids[b], fr, dp, mix, dn, 400 + n * 7)
                  for n, (s, a, b, fr, dp, mix, dn) in enumerate([
        ("left", 0, 4, 18.0, 90.0, {"broadleaf": 0.55, "shrub": 0.3, "cypress": 0.0, "pine": 0.0}, 420.0),
        ("right", 0, 4, 18.0, 90.0, {"broadleaf": 0.5, "shrub": 0.35, "cypress": 0.0, "pine": 0.0}, 420.0),
        ("left", 5, 15, 20.0, 80.0, {"broadleaf": 0.6, "shrub": 0.3, "cypress": 0.0, "pine": 0.0}, 380.0),
        ("right", 5, 15, 20.0, 80.0, {"broadleaf": 0.6, "shrub": 0.3, "cypress": 0.0, "pine": 0.0}, 380.0)])],
    "kerbs": [], "walls": [], "structures": [], "runoffAreas": [], "elevationPoints": [], "sectorLines": [],
    "profileSlices": [], "cornerNames": {}}}
json.dump(doc, open(sys.argv[1], "w"), indent=1)
print("wrote", sys.argv[1])
