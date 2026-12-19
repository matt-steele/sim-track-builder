## The export presets of the unified Export dialog (File > Export, Ctrl+E): named sets of
## outputs, kept as data so the dialog, the menu and the tests read one table. A preset
## either runs a quick export module (`target`, see export_targets.gd) or a polished export
## of `formats` (polish_request.gd). Ticking boxes by hand that match no preset is Custom.
extends RefCounted

const PolishRequest := preload("res://ui/shell/polish_request.gd")

## Id of the preset that writes the AC folder directly, with no Blender.
const QUICK_AC := "quick_ac"
## Id of the preset that writes the .kn5 package through Blender.
const AC_POLISHED := "ac_polished"
## Id of the preset that writes the .stbg package through Blender.
const FORMULA_LIBRE := "formula_libre"
## Id of the preset that writes both packages through Blender.
const EVERYTHING := "everything"
## Id of the preset that writes the Blender Toolkit work packet.
const BLENDER_PACKET := "blender_packet"
## Id given to a set of ticks that matches no preset.
const CUSTOM := "custom"
## The preset used when none was ever chosen: the quick export Ctrl+E always did.
const DEFAULT := QUICK_AC
## Label of the Custom entry.
const CUSTOM_LABEL := "Custom"
## Separator of the formats saved in the preferences.
const FORMATS_SEPARATOR := ","

## The built-in presets, in display order. `target` is the export module a quick preset
## runs ("" for a polished one); `formats` are the polished packages it writes.
const PRESETS := [
	{"id": QUICK_AC, "label": "Quick AC", "target": "assetto_corsa", "formats": []},
	{"id": AC_POLISHED, "label": "AC polished", "target": "", "formats": [PolishRequest.FORMAT_KN5]},
	{"id": FORMULA_LIBRE, "label": "Formula Libre", "target": "", "formats": [PolishRequest.FORMAT_STBG]},
	{"id": EVERYTHING, "label": "Everything", "target": "", "formats": PolishRequest.FORMATS},
	{"id": BLENDER_PACKET, "label": "Blender packet", "target": "blender_toolkit", "formats": []},
]


## The preset saved as `id`, or an empty dictionary when there is none by that id.
static func find(id: String) -> Dictionary:
	for preset: Dictionary in PRESETS:
		if preset["id"] == id:
			return preset
	return {}


## The id of the preset at `index` in PRESETS; Custom for any other index.
static func id_from_index(index: int) -> String:
	return PRESETS[index]["id"] if index >= 0 and index < PRESETS.size() else CUSTOM


## The label shown for `id` (Custom, or the preset's own).
static func label_of(id: String) -> String:
	var preset := find(id)
	return CUSTOM_LABEL if preset.is_empty() else preset["label"]


## Whether `id` is a quick preset: it runs an export module and needs no Blender.
static func is_quick(id: String) -> bool:
	return not find(id).get("target", "").is_empty()


## Whether `id` needs Blender: a polished preset, or Custom with anything ticked.
static func needs_blender(id: String) -> bool:
	return not is_quick(id)


## The preset whose polished `formats` are exactly the ones given, or Custom.
## Quick presets are never found this way: they have no formats to match.
static func id_for_formats(formats: Array) -> String:
	for preset: Dictionary in PRESETS:
		var wanted: Array = preset["formats"]
		if not wanted.is_empty() and wanted.size() == formats.size() and wanted.all(func(f: String) -> bool: return formats.has(f)):
			return preset["id"]
	return CUSTOM


## `formats` as the text kept in the preferences.
static func formats_to_text(formats: Array) -> String:
	return FORMATS_SEPARATOR.join(formats)


## The formats in preferences `text`; unknown names are dropped.
static func formats_from_text(text: String) -> Array:
	var formats := []
	for part: String in text.split(FORMATS_SEPARATOR, false):
		if PolishRequest.FORMATS.has(part):
			formats.append(part)
	return formats
