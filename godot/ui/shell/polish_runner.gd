## Runs a polished export (File > Export > Polished export): the common Blender stage,
## then the kn5 package and/or the .stbg Godot plus tool (TP-142 to TP-145). This base class
## is the interface the dialog talks to and is the stand-in until those stages exist: it
## reports itself unavailable, so the editor falls back to the quick AC export (TP-146).
extends RefCounted

## Why a polished export cannot run yet; the real runner returns "" from `unavailable_reason`.
const NOT_BUILT_TEXT := "The polished export pipeline is not built yet (TP-142 to TP-145). Use the quick export."


## Why the runner cannot run now (Blender missing, stage not built), or "" when it can.
func unavailable_reason() -> String:
	return NOT_BUILT_TEXT


## Starts `request` (a polish_request.gd). Returns false when it could not start.
func run(_request: RefCounted) -> bool:
	return false
