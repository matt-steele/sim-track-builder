## The export modules the app knows, in File > Export to order. Adding a simulator
## means adding its target script to TARGETS; nothing else in the editor changes.
extends RefCounted

## Target scripts, in menu order; the first is the default.
const TARGETS := [
	preload("res://ui/shell/ac_export_target.gd"),
	preload("res://ui/shell/blender_export_target.gd"),
]


## One instance of every target, in menu order.
static func all() -> Array:
	var targets := []
	for script: GDScript in TARGETS:
		targets.append(script.new())
	return targets


## The target saved as `id`, or the default one when there is none by that id.
static func by_id(id: String) -> RefCounted:
	var targets := all()
	for target: RefCounted in targets:
		if target.id() == id:
			return target
	return targets[0]
