# env-1 Temperate v003
Answers the v001 review: trees, walls and kerbs drew white because manifest materials had no texture and no tint.
Code: adapter/class_defaults.gd gives each material class a fallback colour and roughness, used only when a material has neither albedo map nor tint (bark brown, foliage green, kerb red, etc). Merged overnight/common (env-4 lighting.post) into this branch.
Not fixed here: exposure (env-4 owns it); the 4x4 placeholder texture on road/kerbs/walls comes from the export stage (Blender/package), next target.
Reviewer: re-export, add preset.json grass look, compare to v001 trees and walls.
