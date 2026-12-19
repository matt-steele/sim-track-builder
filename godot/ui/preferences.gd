## The user's remembered choices, kept in a small config file that survives
## between runs: the last folders used to open, save and export, and the last
## export track id. Panels see only `get_text`, `folder` and `set_text`, so the
## storage could be swapped for another object with the same methods (tests do
## this with a temporary file). The path is a parameter, never hard-coded.
extends RefCounted

## Where the preferences live unless a path is given.
const DEFAULT_PATH := "user://preferences.cfg"
## Where the user's saved profile and kerb presets live (a JSON file the core reads and writes).
const PRESETS_PATH := "user://user_presets.json"
## The config section holding every value.
const SECTION := "remembered"
## Keys of the remembered values.
const KEY_OPEN_FOLDER := "open_folder"
const KEY_SAVE_FOLDER := "save_folder"
const KEY_EXPORT_FOLDER := "export_folder"
const KEY_TRACK_ID := "track_id"
## The map camera (scale, offset, angle) and the window's size, position and maximised flag.
const KEY_CAMERA := "map_camera"
const KEY_WINDOW := "window"
## Where the user left each floating card: card id to {x, y} in canvas pixels.
const KEY_CARD_POSITIONS := "card_positions"
## Where the user left each global dialog: dialog id to {x, y} in window pixels.
const KEY_DIALOG_POSITIONS := "dialog_positions"
## Display units: "metric" or "imperial" (ui/units.gd). Files always store metres.
const KEY_UNITS := "units"
## The view each tool takes when the one showing does not suit it: tool id to MapArea.View.
const KEY_TOOL_VIEWS := "tool_views"
## Which map layers are drawn (ui/map_layers.gd): layer id to a bool.
const KEY_MAP_LAYERS := "map_layers"
## The most recently opened or saved track files, newest first (File > Open recent).
const KEY_RECENT_FILES := "recent_files"
## The export target picked under File > Export to (ui/shell/export_targets.gd).
const KEY_EXPORT_TARGET := "export_target"
## The last preset exported with (ui/shell/export_presets.gd) and, for Custom, its formats.
const KEY_EXPORT_PRESET := "export_preset"
const KEY_EXPORT_FORMATS := "export_formats"
## The track file being edited, so the title shows it again after a restart; empty when untitled.
const KEY_CURRENT_FILE := "current_file"
## How many recent files are kept.
const RECENT_LIMIT := 8

## The file this object reads and writes.
var path: String
var _config := ConfigFile.new()


func _init(file_path := DEFAULT_PATH) -> void:
	path = file_path


## Reads the file. Returns false (and keeps nothing) when it is missing or unreadable.
func load_file() -> bool:
	_config = ConfigFile.new()
	return _config.load(path) == OK


## Writes every value to the file. Returns false if it could not be written.
func save_file() -> bool:
	return _config.save(path) == OK


## The stored text for `key`, or `fallback` when none is stored.
func get_text(key: String, fallback := "") -> String:
	return str(get_value(key, fallback))


## The stored folder for `key` if it still exists on disk, otherwise `fallback`.
func folder(key: String, fallback := "") -> String:
	var stored := get_text(key)
	return stored if stored != "" and DirAccess.dir_exists_absolute(stored) else fallback


## Stores `value` under `key` and saves at once, so a crash loses nothing. Returns true if saved.
func set_text(key: String, value: String) -> bool:
	_config.set_value(SECTION, key, value)
	return save_file()


## The remembered recent files, newest first. A copy: ConfigFile hands out the stored
## array itself, so changing it in place would change the stored value too.
func recent_files() -> PackedStringArray:
	var stored: Variant = get_value(KEY_RECENT_FILES, PackedStringArray())
	return (stored as PackedStringArray).duplicate() if stored is PackedStringArray else PackedStringArray()


## Puts `file_path` first in the recent files (once), keeps at most RECENT_LIMIT and
## saves. Returns true if saved.
func add_recent_file(file_path: String) -> bool:
	var files := recent_files()
	var at := files.find(file_path)
	if at >= 0:
		files.remove_at(at)
	files.insert(0, file_path)
	if files.size() > RECENT_LIMIT:
		files.resize(RECENT_LIMIT)
	put_value(KEY_RECENT_FILES, files)
	return save_file()


## The stored value (any type) for `key`, or `fallback` when none is stored.
func get_value(key: String, fallback: Variant = null) -> Variant:
	# Checked first: ConfigFile logs an error for a missing key when the default is null.
	if not _config.has_section_key(SECTION, key):
		return fallback
	return _config.get_value(SECTION, key, fallback)


## Stores any value under `key` without saving; call `save_file` afterwards. Used to write several values at once.
func put_value(key: String, value: Variant) -> void:
	_config.set_value(SECTION, key, value)
