## One export module (File > Export to): a simulator the track can be written for.
## Today there is only Assetto Corsa (ac_export_target.gd), which Formula Libre also
## loads; a new simulator is a new script extending this one, added to
## export_targets.gd. The base class is the interface and does nothing itself.
extends RefCounted


## Stable id, saved in preferences when the target is picked.
func id() -> String:
	return ""


## Name shown in the menu and the status, such as "Assetto Corsa".
func label() -> String:
	return ""


## A short note shown beside the name, such as "also loads in Formula Libre".
func note() -> String:
	return ""


## Starts an export through `exporter` (the export settings panel, which holds the
## folder and track id). Returns false, with the reason reported, if it could not start.
func start_export(_exporter: Node) -> bool:
	return false
