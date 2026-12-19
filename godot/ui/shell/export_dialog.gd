## File > Export... (Ctrl+E, TP-141): the one place every export starts. Three sections read
## top to bottom: what (a preset and its outputs), where (track id, folder and, for the quick
## AC export, live re-export) and a note on what the choice needs. Pressing Export sends the
## filled-in request (polish_request.gd) on `requested`; the editor runs it as a quick
## export module or a polished export. The destination group belongs to the export panel
## (export_panel.gd), which this dialog adopts so there is one folder field, not three.
extends ConfirmationDialog

const ExportPresets := preload("res://ui/shell/export_presets.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")
const BlenderStrip := preload("res://ui/shell/blender_strip.gd")

## Sent when the user confirms a request that is ready to run.
signal requested(request: RefCounted)

## Dialog title.
const TITLE_TEXT := "Export"
## Text of the confirm button.
const EXPORT_TEXT := "Export"
## Label of the preset chooser.
const PRESET_TEXT := "Preset"
## Heading of the outputs section.
const OUTPUTS_TEXT := "Outputs"
## Heading of the destination section.
const DESTINATION_TEXT := "Destination"
## Label of the kn5 tick box.
const KN5_TEXT := ".kn5 (Assetto Corsa and Formula Libre). Needs Blender."
## Label of the stbg tick box.
const STBG_TEXT := ".stbg (Formula Libre native). Needs Blender."
## Label of the preview exe tick box.
const PREVIEW_TEXT := "Preview exe (planned, needs .stbg)"
## Tooltip of the preview exe tick box, which is off until STBG-23 lands.
const PREVIEW_TIP := "Planned (STBG-23); not available yet."
## Explains a quick preset.
const QUICK_NOTE := "Writes the kn5 location files straight from the editor with no Blender step."
## Explains the polished presets.
const POLISHED_NOTE := "Uses Blender to improve visual fidelity, then writes-out files for the chosen platform."
## Explains the Blender packet preset.
const PACKET_NOTE := "Writes the work packet (contract JSON, height data, AC zip) for a Blender project."
## Footer button that falls back to the no-Blender export while Blender is not ready, and the
## action id it sends.
const QUICK_INSTEAD_TEXT := "Quick AC export instead"
const QUICK_INSTEAD_ACTION := "quick_instead"
## Size of the dialog, pixels.
const SIZE := Vector2i(480, 520)
## Largest share of the window the dialog may take, so its buttons stay in view.
const MAX_WINDOW_SHARE := 0.9
## Width the wrapped texts wrap at, pixels. Without it the texts wrap one word per line, the
## dialog grows very tall and its Export and Cancel buttons fall below the window.
const TEXT_WIDTH := 440.0

## The tick box for each format, by format id.
var format_boxes := {}
## Preview exe tick box (disabled placeholder).
var preview_box := CheckBox.new()
## Chooses the preset; its last entry is Custom.
var preset_choice := OptionButton.new()
## Where the destination group goes once a panel is bound.
var destination_slot := VBoxContainer.new()
## Says what the chosen preset does.
var note := Label.new()
## Blender's state, shown when the request needs Blender (hidden for quick presets).
var strip: PanelContainer = BlenderStrip.new()
## Reads Blender's state and runs its download (null until `bind_blender`).
var blender_reader: RefCounted
## Whether Blender is ready, or not needed by the request.
var blender_ok := true
## The footer fallback button.
var quick_instead: Button
## Says why Export is off; hidden while the request is ready.
var hint := Label.new()
## The export panel whose destination this dialog shows (null until `bind_panel`).
var panel: Node
## Whether the typed track id follows AC's rule.
var id_ok := true
## Stops the tick boxes and the chooser from answering each other while one sets the other.
var _syncing := false


func _init() -> void:
	title = TITLE_TEXT
	ok_button_text = EXPORT_TEXT
	size = SIZE
	var box := VBoxContainer.new()
	box.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_add_preset_row(box)
	_add_label(box, OUTPUTS_TEXT)
	_add_format(box, PolishRequest.FORMAT_KN5, KN5_TEXT)
	_add_format(box, PolishRequest.FORMAT_STBG, STBG_TEXT)
	preview_box.text = PREVIEW_TEXT
	preview_box.tooltip_text = PREVIEW_TIP
	preview_box.disabled = true
	box.add_child(preview_box)
	_wrap(note)
	box.add_child(note)
	_add_label(box, DESTINATION_TEXT)
	box.add_child(destination_slot)
	strip.action_pressed.connect(_on_strip_action)
	box.add_child(strip)
	_wrap(hint)
	box.add_child(hint)
	add_child(box)
	quick_instead = add_button(QUICK_INSTEAD_TEXT, false, QUICK_INSTEAD_ACTION)
	custom_action.connect(_on_custom_action)
	confirmed.connect(_on_confirmed)
	refresh()


## Adopts `export_panel`'s destination group (track id, folder, live re-export) and follows
## its id check, so Export stays off while the id is wrong.
func bind_panel(export_panel: Node) -> void:
	panel = export_panel
	export_panel.destination.reparent(destination_slot, false)
	export_panel.id_checked.connect(_on_id_checked)
	export_panel.folder_changed.connect(refresh)
	id_ok = export_panel.check_id()
	refresh()


## Shows Blender's state from `reader` (blender_status_reader.gd) and follows its download.
func bind_blender(reader: RefCounted) -> void:
	blender_reader = reader
	reader.changed.connect(refresh)
	refresh()


## Opens the dialog with `preset_id` chosen; for Custom, `formats` are ticked.
func open_with(preset_id: String, formats: Array) -> void:
	select_preset(preset_id, formats)
	# Shrink to the content (a dialog reopened after a long hint keeps its old height), then
	# centre it, keeping it inside the window.
	reset_size()
	popup_centered_clamped(SIZE, MAX_WINDOW_SHARE)


## Chooses `preset_id` and ticks its outputs; Custom keeps `formats` ticked instead.
func select_preset(preset_id: String, formats := []) -> void:
	_syncing = true
	var preset := ExportPresets.find(preset_id)
	var ticked: Array = formats if preset.is_empty() else preset["formats"]
	for format: String in PolishRequest.FORMATS:
		format_boxes[format].button_pressed = ticked.has(format)
	preset_choice.select(_index_of(preset_id))
	_syncing = false
	refresh()


## The id of the preset the dialog shows now (Custom when the ticks match none).
func preset_id() -> String:
	return ExportPresets.id_from_index(preset_choice.get_selected_id())


## The request the dialog currently describes.
func current_request() -> RefCounted:
	var request: RefCounted = PolishRequest.new()
	for format: String in PolishRequest.FORMATS:
		request.set_format(format, format_boxes[format].button_pressed)
	request.preset = preset_id()
	request.quick = ExportPresets.is_quick(request.preset)
	request.folder = "" if panel == null else panel.out_dir.text
	request.preview_exe = preview_box.button_pressed
	return request


## Shows what stops the request, what the preset does, and turns Export off meanwhile.
func refresh() -> void:
	var request := current_request()
	var problem: String = request.problem()
	hint.text = problem
	hint.visible = not problem.is_empty()
	_refresh_blender(request)
	get_ok_button().disabled = not (problem.is_empty() and id_ok and blender_ok)
	note.text = _note_for(request.preset)
	# The live switch only makes sense where no Blender runs on every edit.
	if panel != null:
		panel.live.visible = request.preset == ExportPresets.QUICK_AC
		if not panel.live.visible:
			panel.live.button_pressed = false


## Shows the strip when `request` needs Blender, and notes whether Export may go ahead.
func _refresh_blender(request: RefCounted) -> void:
	var needed: bool = blender_reader != null and not request.quick
	strip.visible = needed
	quick_instead.visible = false
	blender_ok = true
	if not needed:
		return
	var status: RefCounted = blender_reader.read()
	strip.show_status(status)
	blender_ok = status.is_ready()
	quick_instead.visible = not blender_ok


## The strip's button: starts the download, or cancels the one running.
func _on_strip_action(downloading: bool) -> void:
	if downloading:
		blender_reader.cancel()
	else:
		blender_reader.install()
	refresh()


## The footer fallback: chooses the Quick AC preset.
func _on_custom_action(action: String) -> void:
	if action == QUICK_INSTEAD_ACTION:
		select_preset(ExportPresets.QUICK_AC)


## What the preset `id` does, in one line.
func _note_for(id: String) -> String:
	if id == ExportPresets.BLENDER_PACKET:
		return PACKET_NOTE
	return QUICK_NOTE if ExportPresets.is_quick(id) else POLISHED_NOTE


## The chooser's index for `preset_id` (the last one, Custom, when there is no such preset).
func _index_of(preset_id: String) -> int:
	for i in preset_choice.item_count:
		if ExportPresets.id_from_index(preset_choice.get_item_id(i)) == preset_id:
			return i
	return preset_choice.item_count - 1


## Adds the preset row: its label and chooser.
func _add_preset_row(parent: Control) -> void:
	_add_label(parent, PRESET_TEXT)
	for i in ExportPresets.PRESETS.size():
		preset_choice.add_item(ExportPresets.PRESETS[i]["label"], i)
	preset_choice.add_item(ExportPresets.CUSTOM_LABEL, ExportPresets.PRESETS.size())
	preset_choice.item_selected.connect(_on_preset_chosen)
	parent.add_child(preset_choice)


## Adds a section label to `parent`.
func _add_label(parent: Control, text: String) -> void:
	var label := Label.new()
	label.text = text
	parent.add_child(label)


## Makes `label` wrap at the dialog's text width and hide while empty.
func _wrap(label: Label) -> void:
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.custom_minimum_size.x = TEXT_WIDTH


## Adds one format tick box to `parent`.
func _add_format(parent: Control, format: String, text: String) -> void:
	var tick := CheckBox.new()
	tick.text = text
	tick.toggled.connect(_on_format_toggled)
	format_boxes[format] = tick
	parent.add_child(tick)


## The chooser changed: ticks that preset's outputs.
func _on_preset_chosen(index: int) -> void:
	if _syncing:
		return
	var chosen := ExportPresets.id_from_index(preset_choice.get_item_id(index))
	select_preset(chosen, _ticked())


## A tick box changed: the chooser follows to the matching preset, or Custom.
func _on_format_toggled(_on: bool) -> void:
	if _syncing:
		return
	_syncing = true
	preset_choice.select(_index_of(ExportPresets.id_for_formats(_ticked())))
	_syncing = false
	refresh()


## The formats ticked now.
func _ticked() -> Array:
	var formats := []
	for format: String in PolishRequest.FORMATS:
		if format_boxes[format].button_pressed:
			formats.append(format)
	return formats


## The panel checked the track id.
func _on_id_checked(ok: bool) -> void:
	id_ok = ok
	refresh()


## Sends the request when it is ready.
func _on_confirmed() -> void:
	var request := current_request()
	if request.problem().is_empty() and id_ok and blender_ok:
		requested.emit(request)
