# Sim testing: road seams and crossovers

- **2026-12-21: **2026-12-21: Seam fixed by copying triangle corners and repeating the layer maps, height tolerance 3 m.** Alternatives: split the triangles at the line; shader fix from derivatives; compare 3D distance. Why: copies keep the mesh and need only repeat_enable; height tolerance keeps banked roads and rejects bridge decks, with a fallback to any height.
