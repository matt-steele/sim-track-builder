## What the user asked for in File > Export > Polished export (TP-141): which packages to
## write, where, and whether to run the preview exe. A plain value the dialog fills in and
## the polish runner (polish_runner.gd) reads. It holds no engine objects.
extends RefCounted

## Id of the kn5 package (Assetto Corsa and Formula Libre content).
const FORMAT_KN5 := "kn5"
## Id of the .stbg package (Formula Libre's own, written by the Godot plus tool, STBG-22).
const FORMAT_STBG := "stbg"
## Every format the dialog offers, in display order.
const FORMATS := [FORMAT_KN5, FORMAT_STBG]
## Reason given when no format is ticked.
const NO_FORMAT_TEXT := "Pick .kn5, .stbg or both."
## Reason given when no output folder is set.
const NO_FOLDER_TEXT := "Choose a folder to write the export to."

## The formats to write, a subset of FORMATS.
var formats: Array[String] = []
## The folder the packages are written to.
var folder := ""
## Whether to also build the preview exe (placeholder for STBG-23; never acted on yet).
var preview_exe := false
## Id of the preset (export_presets.gd) the request came from, or "" when unknown.
var preset := ""
## Whether this is a quick export (an export module, no Blender), which needs no format.
var quick := false


## Ticks or unticks `format`; unknown formats are ignored, and a format is never listed twice.
func set_format(format: String, on: bool) -> void:
	# Step 1: only known formats count.
	if not FORMATS.has(format):
		return
	# Step 2: add or remove it, keeping display order.
	if on and not formats.has(format):
		formats.append(format)
		formats.sort_custom(func(a: String, b: String) -> bool: return FORMATS.find(a) < FORMATS.find(b))
	elif not on:
		formats.erase(format)


## Whether `format` is ticked.
func wants(format: String) -> bool:
	return formats.has(format)


## What stops the request from running, or "" when it is ready.
func problem() -> String:
	if formats.is_empty() and not quick:
		return NO_FORMAT_TEXT
	if folder.strip_edges().is_empty():
		return NO_FOLDER_TEXT
	return ""
