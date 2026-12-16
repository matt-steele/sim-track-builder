## The real ground part of the Land terrain card (T-058): import a GeoTIFF height map
## round the track's place (set in the Sky card), then line it up with the layout: the
## base height is the real height that is 0 m in the track, and the shift slides the
## ground east and north. The map shades the imported ground under the layout, so its
## valleys and ridges can be matched to the photo. Terrain points, curves and generated
## hills add on top. Limits come from the core (NFR-18). The Land terrain card shows this
## section and passes its edits on.
extends VBoxContainer

## An edit was tried; `error` is empty on success or says why it was refused.
signal edit_done(error: String)

const EditorTheme := preload("res://ui/editor_theme.gd")
const UnitSpin := preload("res://ui/unit_spin.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")

## Words shown in the section.
const HEADING_TEXT := "Real ground"
const IMPORT_TEXT := "Import GeoTIFF..."
const REPLACE_TEXT := "Replace GeoTIFF..."
const REMOVE_TEXT := "Remove"
const NONE_TEXT := "No real ground: the land starts flat"
const SUMMARY_TEXT := "%s · %.0f m spacing · %.0f to %.0f m"
const IMPORTED_TEXT := "Imported: the file covers %d%% of the ground round the track"
const HINT_TEXT := "Import a GeoTIFF height map (latitude and longitude, UTM or Web Mercator), such as SRTM, Copernicus or a national lidar tile. It is placed at the track's place from the Sky card, with that place at the map's origin. Base height is the real height that is 0 m in the track; shift slides the ground to line its valleys and ridges up with the photo."
const FILTER := "*.tif, *.tiff ; GeoTIFF height maps"
## Remembers the folder of the last file chosen.
const FOLDER_KEY := "ground_folder"
## Steps of the boxes, metres (the base height matches the core's tenth of a metre).
const DATUM_STEP_M := 0.1
const SHIFT_STEP_M := 1.0
## A share in the core, a percentage in the card.
const PERCENT := 100.0

var summary := Label.new()
var import_button := Button.new()
var remove_button := Button.new()
var datum_spin: SpinBox = UnitSpin.new()
var east_spin: SpinBox = UnitSpin.new()
var north_spin: SpinBox = UnitSpin.new()
var hint := Label.new()
var dialog := FileDialog.new()
## The global look and remembered place of the file dialog.
var place: RefCounted = GlobalDialog.new(dialog, "ground_file", null)
## The track being edited.
var session: TrackSession
## Gives the remembered choices (ui/preferences.gd) or null; the card's, which are set
## after it is built.
var prefs_source := func() -> RefCounted: return null


## Builds the controls for `track_session`; `heading` makes the section's title.
func build(track_session: TrackSession, heading: Callable) -> void:
	session = track_session
	var limits := TrackSession.ground_import_limits()
	add_theme_constant_override("separation", EditorTheme.SPACING_FIELD)
	add_child(heading.call(HEADING_TEXT))
	summary.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	add_child(summary)
	var buttons := HBoxContainer.new()
	import_button.pressed.connect(show_dialog)
	remove_button.text = REMOVE_TEXT
	remove_button.pressed.connect(remove)
	buttons.add_child(import_button)
	buttons.add_child(remove_button)
	add_child(buttons)
	var shift: float = limits["max_shift"]
	_add_row("Base height", datum_spin, -limits["max_datum"], limits["max_datum"], DATUM_STEP_M)
	_add_row("Shift east", east_spin, -shift, shift, SHIFT_STEP_M)
	_add_row("Shift north", north_spin, -shift, shift, SHIFT_STEP_M)
	hint.text = HINT_TEXT
	hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	add_child(hint)
	dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	dialog.access = FileDialog.ACCESS_FILESYSTEM
	dialog.filters = PackedStringArray([FILTER])
	dialog.file_selected.connect(import_file)
	add_child(dialog)


## Adds a labelled number box from `low` to `high` in `step`s that applies on change.
func _add_row(text: String, spin: SpinBox, low: float, high: float, step: float) -> void:
	var row := HBoxContainer.new()
	var label := Label.new()
	label.text = text
	label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	row.add_child(label)
	spin.set_metric_range(low, high, step)
	spin.metric_changed.connect(func(_value: float) -> void: align())
	row.add_child(spin)
	add_child(row)


## Opens the file dialog in the folder last used.
func show_dialog() -> void:
	var prefs: RefCounted = prefs_source.call()
	if prefs != null:
		var folder: String = prefs.folder(FOLDER_KEY, "")
		if folder != "":
			dialog.current_dir = folder
	place.prefs = prefs
	place.show()


## Imports the GeoTIFF at `path`; returns true when it was accepted.
func import_file(path: String) -> bool:
	var prefs: RefCounted = prefs_source.call()
	if prefs != null:
		prefs.set_text(FOLDER_KEY, path.get_base_dir())
	var result: Dictionary = session.import_ground(path)
	var error: String = result["error"]
	refresh()
	if error == "":
		summary.text += "\n" + IMPORTED_TEXT % roundi(result["covered"] * PERCENT)
	edit_done.emit(error)
	return error == ""


## Sets the base height and shift from the boxes; returns true when accepted. A refused
## value puts the boxes back to the track's.
func align() -> bool:
	var error: String = session.align_imported_ground(datum_spin.metric_value(), east_spin.metric_value(), north_spin.metric_value())
	if error != "":
		refresh()
	edit_done.emit(error)
	return error == ""


## Removes the imported ground; returns true when it was removed.
func remove() -> bool:
	var error: String = session.remove_imported_ground()
	refresh()
	edit_done.emit(error)
	return error == ""


## Shows the track's imported ground; the alignment is greyed out without one.
func refresh() -> void:
	var ground: Dictionary = session.imported_ground()
	var has := not ground.is_empty()
	import_button.text = REPLACE_TEXT if has else IMPORT_TEXT
	remove_button.disabled = not has
	summary.text = SUMMARY_TEXT % [ground["source"], ground["spacing"], ground["low"], ground["high"]] if has else NONE_TEXT
	datum_spin.show_metric(ground.get("datum", 0.0))
	east_spin.show_metric(ground.get("shift_east", 0.0))
	north_spin.show_metric(ground.get("shift_north", 0.0))
	for spin: SpinBox in [datum_spin, east_spin, north_spin]:
		spin.editable = has
