## The editor window (VIZ-12): the top-down schematic on the right, and on the
## left the toolbar, the element list, the selected element's attributes, the
## whole-track settings and export. Every edit goes to the shared TrackSession,
## then every panel and the view refresh from it, so all edits are live.
extends Control

const TrackViewScript := preload("res://ui/track_view.gd")
const FileBar := preload("res://ui/file_bar.gd")
const ElementList := preload("res://ui/element_list.gd")
const ElementPanel := preload("res://ui/element_panel.gd")
const LayoutPanel := preload("res://ui/layout_panel.gd")
const ExportPanel := preload("res://ui/export_panel.gd")

## Width of the side panel, pixels.
const PANEL_WIDTH := 380.0
## Spacing between sections, pixels.
const GAP := 12
## Colour of error messages.
const ERROR_COLOUR := Color(1.0, 0.55, 0.5)

var session := TrackSession.new()
var view: Control = TrackViewScript.new()
var file_bar: VBoxContainer = FileBar.new()
var element_list: VBoxContainer = ElementList.new()
var element_panel: VBoxContainer = ElementPanel.new()
var layout_panel: VBoxContainer = LayoutPanel.new()
var export_panel: VBoxContainer = ExportPanel.new()
var status := Label.new()
## The kind menu shown by the view's + buttons, and which end it adds to.
var end_menu := PopupMenu.new()
var _add_at_start := false


func _ready() -> void:
	_build_ui()
	for panel in panels():
		panel.setup(session)
		panel.edited.connect(on_edited)
		panel.selection_changed.connect(refresh)
		panel.failed.connect(show_error)
	file_bar.fit_requested.connect(view.fit)
	export_panel.exported.connect(func(ok: bool, message: String) -> void: show_status(message, not ok))
	view.session = session
	view.element_picked.connect(pick)
	view.end_pressed.connect(show_end_menu)
	refresh()


## The side panels, top to bottom.
func panels() -> Array:
	return [file_bar, element_list, element_panel, layout_panel, export_panel]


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
	title.text = "Sim Track Builder (core %s)" % TrackSession.core_version()
	side.add_child(title)
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	status.visible = false
	side.add_child(status)
	for panel in panels():
		side.add_child(panel)
	view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	view.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_child(view)
	for kind in TrackSession.kind_names():
		end_menu.add_item(kind.capitalize())
	end_menu.index_pressed.connect(add_at_end_menu)
	add_child(end_menu)


## After a successful edit: clear old errors, refresh everything, and schedule a live export.
func on_edited() -> void:
	show_status("", false)
	refresh()
	export_panel.on_edited()


## Shows a refused edit's reason, and puts every control back to the session's real values.
func show_error(message: String) -> void:
	show_status(message, true)
	refresh()


## Shows a message in the status line; errors are coloured.
func show_status(message: String, is_error: bool) -> void:
	status.text = message
	status.visible = message != ""
	status.add_theme_color_override("font_color", ERROR_COLOUR if is_error else Color.WHITE)


## Refreshes every panel and the view from the session.
func refresh() -> void:
	for panel in panels():
		panel.refresh()
	view.show_session(session)


## Selects the element clicked in the view (or clears the selection).
func pick(index: int) -> void:
	session.select(index)
	refresh()


## Opens the kind menu for a + button at the start or the finish.
func show_end_menu(at_start: bool) -> void:
	_add_at_start = at_start
	end_menu.position = Vector2i(get_global_mouse_position())
	end_menu.popup()


## Adds the `kind_index`-th type at the end the menu was opened for.
func add_at_end_menu(kind_index: int) -> bool:
	var kind: String = TrackSession.kind_names()[kind_index]
	var error: String = session.prepend(kind) if _add_at_start else session.append(kind)
	if error != "":
		show_error(error)
		return false
	on_edited()
	return true


func _unhandled_key_input(event: InputEvent) -> void:
	var key := event as InputEventKey
	if key == null or not key.pressed or key.echo:
		return
	handle_shortcut(key)


## Ctrl+Z undo, Ctrl+Shift+Z or Ctrl+Y redo, Delete removes the selection. Returns true if handled.
func handle_shortcut(key: InputEventKey) -> bool:
	var command := key.ctrl_pressed or key.meta_pressed
	if command and key.keycode == KEY_Z and not key.shift_pressed:
		return file_bar.undo()
	if command and (key.keycode == KEY_Y or (key.keycode == KEY_Z and key.shift_pressed)):
		return file_bar.redo()
	if key.keycode == KEY_DELETE and session.selected() >= 0:
		return element_list.delete_selected()
	return false
