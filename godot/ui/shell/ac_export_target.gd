## The Assetto Corsa export module: writes an AC1 track folder, which Formula Libre
## also loads. The writing itself is the export panel's background export (T-051).
extends "res://ui/shell/export_target.gd"

## The target's saved id.
const ID := "assetto_corsa"


func id() -> String:
	return ID


func label() -> String:
	return "Assetto Corsa"


func note() -> String:
	return "also loads in Formula Libre"


func start_export(exporter: Node) -> bool:
	return exporter.export_track()
