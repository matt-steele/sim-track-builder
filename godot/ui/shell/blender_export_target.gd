## The Blender Toolkit export module: writes a work packet (the contract JSON, its height
## grid, the AC folder as a zip, the aerial photo, a save, a README and checksums) for the
## Blender polish project to build on. The writing itself is the export panel's
## background export (T-051, T-244).
extends "res://ui/shell/export_target.gd"

## The target's saved id.
const ID := "blender_toolkit"


func id() -> String:
	return ID


func label() -> String:
	return "Blender Toolkit"


func note() -> String:
	return "work packet with aerial photo"


func start_export(exporter: Node) -> bool:
	return exporter.export_blender_packet()
