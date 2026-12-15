## The editor window (VIZ-12): the top-down schematic on the right, and on the
## left the tools to add, change and remove track elements, close the loop,
## open and save track files, and export an Assetto Corsa track folder.
## Every edit redraws the schematic straight away.
extends Control

## Panel width, pixels.
const PANEL_WIDTH := 340.0
## Spacing between rows, pixels.
const GAP := 6
## Track id offered for export.
const DEFAULT_ID := "my_track"
## Where the bundled presets live, and their file extension.
const PRESET_DIR := "res://presets"
const TRACK_EXTENSION := "stbtrack"
## Element kinds as the core numbers them.
const KIND_STRAIGHT := 0
const KIND_CORNER := 1
const KIND_CHICANE := 2

## Loaded by path so the app runs without the editor's class cache (fresh checkouts, CI).
const TrackViewScript := preload("res://track_view.gd")
const ElementPanelScript := preload("res://element_panel.gd")

var editor := TrackEditor.new()
var view: Control = TrackViewScript.new()
var panel: VBoxContainer = ElementPanelScript.new()
var status := Label.new()
var loop_button := Button.new()
var undo_button := Button.new()
var redo_button := Button.new()
var delete_button := Button.new()
var presets := OptionButton.new()
var track_id := LineEdit.new()
var out_dir := LineEdit.new()
var export_status := Label.new()
var folder_dialog := FileDialog.new()
var open_dialog := FileDialog.new()
var save_dialog := FileDialog.new()
var _preset_paths: Array[String] = []


func _ready() -> void:
	_build_ui()
	panel.edited.connect(refresh)
	view.ground_clicked.connect(_on_ground_clicked)
	_select(-1)


func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed:
		return
	if key.is_command_or_control_pressed() and key.keycode == KEY_Z:
		if key.shift_pressed:
			_redo()
		else:
			_undo()
	elif key.keycode == KEY_DELETE:
		_delete()


## Makes a button that calls `action` and adds it to `parent`.
func _button(parent: Control, text: String, action: Callable, button := Button.new()) -> Button:
	button.text = text
	button.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	button.pressed.connect(action)
	parent.add_child(button)
	return button


func _row(parent: Control) -> HBoxContainer:
	var row := HBoxContainer.new()
	parent.add_child(row)
	return row


func _heading(parent: Control, text: String) -> void:
	parent.add_child(HSeparator.new())
	var label := Label.new()
	label.text = text
	parent.add_child(label)


func _build_ui() -> void:
	var split := HBoxContainer.new()
	split.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(split)
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.x = PANEL_WIDTH
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	split.add_child(scroll)
	var side := VBoxContainer.new()
	side.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	side.add_theme_constant_override("separation", GAP)
	scroll.add_child(side)
	var title := Label.new()
	title.text = "Sim Track Builder (core %s)" % TrackEditor.core_version()
	side.add_child(title)
	_add_edit_tools(side)
	_heading(side, "Selected element")
	side.add_child(panel)
	_add_file_tools(side)
	_add_export_tools(side)
	view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_child(view)
	var fit := Button.new()
	fit.text = "Fit to view"
	fit.pressed.connect(view.fit)
	view.add_child(fit)


## Add, delete, undo, redo, close loop and the status line.
func _add_edit_tools(side: Control) -> void:
	var add := _row(side)
	_button(add, "+ Straight", func() -> void: _add(KIND_STRAIGHT))
	_button(add, "+ Corner", func() -> void: _add(KIND_CORNER))
	_button(add, "+ Chicane", func() -> void: _add(KIND_CHICANE))
	var history := _row(side)
	_button(history, "Delete", _delete, delete_button)
	_button(history, "Undo", _undo, undo_button)
	_button(history, "Redo", _redo, redo_button)
	_button(side, "Close loop", _toggle_loop, loop_button)
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	side.add_child(status)


## Open, save and the bundled presets.
func _add_file_tools(side: Control) -> void:
	_heading(side, "Track files")
	var files := _row(side)
	_button(files, "Open...", func() -> void: open_dialog.popup_centered_ratio(0.6))
	_button(files, "Save as...", func() -> void: save_dialog.popup_centered_ratio(0.6))
	for dialog in [open_dialog, save_dialog, folder_dialog]:
		dialog.access = FileDialog.ACCESS_FILESYSTEM
		add_child(dialog)
	open_dialog.file_mode = FileDialog.FILE_MODE_OPEN_FILE
	save_dialog.file_mode = FileDialog.FILE_MODE_SAVE_FILE
	for dialog in [open_dialog, save_dialog]:
		dialog.add_filter("*.%s" % TRACK_EXTENSION, "Track files")
	open_dialog.file_selected.connect(open_file)
	save_dialog.file_selected.connect(save_file)
	presets.add_item("Start from a preset...")
	for file in DirAccess.get_files_at(PRESET_DIR):
		if file.get_extension() == TRACK_EXTENSION:
			_preset_paths.append(PRESET_DIR.path_join(file))
			presets.add_item(file.get_basename())
	presets.item_selected.connect(_on_preset)
	side.add_child(presets)


## Track id, export folder, Export button and its result.
func _add_export_tools(side: Control) -> void:
	_heading(side, "Export to Assetto Corsa")
	track_id.text = DEFAULT_ID
	track_id.placeholder_text = "Track id (folder name)"
	side.add_child(track_id)
	out_dir.text = _default_folder()
	side.add_child(out_dir)
	_button(side, "Choose folder...", func() -> void: folder_dialog.popup_centered_ratio(0.6))
	folder_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	folder_dialog.dir_selected.connect(func(path: String) -> void: out_dir.text = path)
	_button(side, "Export track", export_track)
	export_status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	side.add_child(export_status)


## Documents if the system has one, else the app's own data folder.
func _default_folder() -> String:
	var docs := OS.get_system_dir(OS.SYSTEM_DIR_DOCUMENTS)
	return docs if docs != "" else OS.get_user_data_dir()


## Redraws the schematic and updates the buttons and status line.
func refresh() -> void:
	var state: Dictionary = editor.status()
	view.set_track(editor.preview(), state["closed"], editor.selected())
	undo_button.disabled = not state["can_undo"]
	redo_button.disabled = not state["can_redo"]
	delete_button.disabled = editor.selected() < 0
	loop_button.text = "Open loop" if state["wants_closed"] else "Close loop"
	loop_button.disabled = not (state["wants_closed"] or state["can_close"])
	status.text = _status_text(state)


func _status_text(state: Dictionary) -> String:
	if state["error"] != "":
		return state["error"]
	var text := "Length: %.0f m, %d elements." % [state["length_m"], editor.element_count()]
	if state["closed"]:
		return text + " Closed circuit, ready to export."
	if state["wants_closed"]:
		return text + " Ends are %.1f m apart; line them up to close the loop again." % state["gap_m"]
	if state["can_close"]:
		return text + " The ends meet: press Close loop."
	return text + " Ends are %.1f m apart. Close the loop to export." % state["gap_m"]


func _select(i: int) -> void:
	editor.select(i)
	panel.show_element(editor, editor.selected())
	refresh()


func _add(kind: int) -> void:
	editor.add(kind)
	_select(editor.selected())


func _delete() -> void:
	if editor.selected() < 0:
		return
	var error: String = editor.remove(editor.selected())
	if error != "":
		status.text = error
		return
	_select(editor.selected())


func _undo() -> void:
	editor.undo()
	_select(editor.selected())


func _redo() -> void:
	editor.redo()
	_select(editor.selected())


func _toggle_loop() -> void:
	editor.set_closed(not editor.status()["wants_closed"])
	refresh()


func _on_ground_clicked(point: Vector2) -> void:
	_select(editor.pick(point.x, point.y))


func _on_preset(item: int) -> void:
	presets.select(0)
	if item > 0:
		open_file(ProjectSettings.globalize_path(_preset_paths[item - 1]))


## Opens a track file in place of the current layout. Returns true on success.
func open_file(path: String) -> bool:
	var error: String = editor.load_file(path)
	if error != "":
		status.text = "Could not open %s: %s" % [path.get_file(), error]
		return false
	_select(-1)
	view.fit()
	return true


## Saves the layout. Returns true on success.
func save_file(path: String) -> bool:
	if path.get_extension() != TRACK_EXTENSION:
		path += "." + TRACK_EXTENSION
	var error: String = editor.save_file(path)
	status.text = "Saved %s" % path.get_file() if error == "" else "Could not save: %s" % error
	return error == ""


## Writes the track folder and reports where, or why not. Returns true on success.
func export_track() -> bool:
	var result: Dictionary = editor.export_track(out_dir.text, track_id.text)
	if result["ok"]:
		export_status.text = "Exported to %s\nCopy that folder into assettocorsa/content/tracks." % result["message"]
	else:
		export_status.text = "Export failed: %s" % result["message"]
	return result["ok"]
