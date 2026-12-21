# Export: semantic tags on every exported object

- **2026-12-19: Tags live in the stb_tags ID property per Game object and the kn5 node name is rebuilt from them on export; names they cannot rebuild stay whole as visual labels (exports unchanged). LOD group is the mesh's lod_in-lod_out range; dynamic and mass default to static and 0.** Alternatives: tag every scene object at build time; a separate name field. Why: the Game collection is what is exported, and STBG-6 and STBG-9 read the same tags.
