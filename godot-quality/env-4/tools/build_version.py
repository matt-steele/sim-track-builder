"""Layers one version's hand-authored content onto the editor-saved base layout.
Usage: build_version.py <base.stbtrack> <out.stbtrack> [look.json]"""
import json, sys

base, out = sys.argv[1], sys.argv[2]
doc = json.load(open(base))
sc = doc["scenario"]
els = sc["track"]["elements"]
corners = [e["id"] for e in els if e["kind"] == "corner"]

# Rolling coastal-jungle elevation: gentle swell, a crest and a dip (heights in metres).
HEIGHTS = [(0, 0.0, 6.0), (1, 0.5, 9.0), (4, 0.5, 14.0), (5, 0.5, 18.0), (6, 0.5, 15.0),
           (8, 0.5, 8.0), (10, 0.5, 4.0), (12, 0.5, 7.0)]
sc["elevationPoints"] = [{"id": f"h{i+1}", "element": els[k]["id"], "fraction": f, "leftM": h, "rightM": h, "linked": True}
                         for i, (k, f, h) in enumerate(HEIGHTS)]
# Kerbs on the inside of every corner.
sc["kerbs"] = [{"id": f"k{i+1}", "side": "right" if e["direction"] == "right" else "left", "profile": "rounded",
                "widthM": 1.2, "heightM": 0.05, "start": {"element": e["id"], "fraction": 0.2},
                "end": {"element": e["id"], "fraction": 0.8}}
               for i, e in enumerate(x for x in els if x["kind"] == "corner")]
sc["sectorLines"] = [{"id": "s1", "at": {"element": els[5]["id"], "fraction": 0.5}},
                     {"id": "s2", "at": {"element": els[10]["id"], "fraction": 0.5}}]
NAMES = ["Palm Bend", "Mangrove Esses", "Monsoon Hairpin", "Lagoon Sweep", "Hornbill Turn", "Rain Tree Chicane",
         "Frangipani Corner", "Last Light"]
sc["cornerNames"] = {cid: NAMES[i % len(NAMES)] for i, cid in enumerate(corners)}
# The look settings (post-processing, light strength) travel as scenario.look to the .stbg.
LOOK = json.load(open(sys.argv[3])) if len(sys.argv) > 3 else None
if LOOK:
    sc["look"] = LOOK
json.dump(doc, open(out, "w"), indent=1)
print("wrote", out, len(sc["runoffAreas"]), "areas", len(sc["kerbs"]), "kerbs")
