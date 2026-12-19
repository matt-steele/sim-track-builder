# Export: track space for the Godot master scene

- **2026-12-19: U is distance along, V is signed distance across (left positive); racing frames are a Blender point object with attributes.** Alternatives: V along and U across like the editor UVs; frames as a curve or JSON custom property. Why: spec order is along then across; point attributes hold arrays losslessly and a later STBG-9 writer reads them without parsing.
