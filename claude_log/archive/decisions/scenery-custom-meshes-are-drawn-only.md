# Scenery: Custom meshes are drawn only

- **2026-12-19: A custom item exports as STRUCT_custom nodes with no physics number and never gets a hidden wall copy, whatever its collides flag.** Alternatives: a hidden box collider from the mesh bounds (wrong for a tree or a statue, and cars would stop at an invisible box); mesh-accurate collision (needs convex splitting, a later slice). Why: the ask was graphics-only nodes, and a wrong collider is worse than none. The contract reports collides false for them and the inspector hides the switch.
