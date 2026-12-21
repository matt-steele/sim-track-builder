# Scenery: service road spur ends sink under the road edge

- **2026-12-21: Spur z-fight fixed by tucking the last row 5 cm below the ground (Blender service/spurs.py).** Alternatives: raise the spur over the road (a visible lip), delete the overlap (gap at an angled join), move spurs into the editor. Why: the service road is a Blender-only visual mesh (the editor has no service road), so TP-FR-45 is not crossed; the tuck hides the end under the road's surface (lift 4 cm) with no new geometry.
