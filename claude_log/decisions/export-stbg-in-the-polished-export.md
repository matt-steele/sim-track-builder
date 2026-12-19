# Export: .stbg in the polished export

- **2026-12-19: 2026-12-19: The .stbg stage runs the editor program itself headless (--script res://tools/stbg_tool.gd); STB_GODOT overrides.** Alternatives: ship a separate Godot; call the engine-free stbg-pack. Why: the packer is the StbgPacker class in the Rust extension the editor already loads, and it also loads every mesh and image with the engine's loaders. A built editor may lack res://tools; follow-up for the app bundle.
- **2026-12-19: 2026-12-19: .stbg alone is accepted but still runs the full Blender build, so the kn5 package is written too.** Alternatives: skip the kn5 write. Why: both outputs come from one Blender run by design (STBG-9); the done message names both.
- **2026-12-19: 2026-12-19: An earlier <id>.stbg in the folder is deleted before packing.** Alternatives: fail when it exists. Why: the tool never merges into a package, and the kn5 export likewise replaces its earlier output.
