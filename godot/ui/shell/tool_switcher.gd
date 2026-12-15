## Opens and closes the editing tools (C+ design): one tool at a time, shown in the
## tool card and pressed in the dock. Opening a tool is its edit mode (it turns the
## panel's map editing on), so the old per-card "Edit on map" switches are hidden.
## It also knows which tool owns the current selection, so a click on the map can
## switch the open tool to the clicked object's tool.
extends RefCounted

const Tools := preload("res://ui/shell/tools.gd")

## The editor window (main.gd), whose members hold the panels named in Tools.
var editor: Control
## True while a tool is opening or closing, so the refreshes that causes do not
## switch tools again.
var busy := false


func _init(editor_window: Control) -> void:
	editor = editor_window


## The panel of tool `id`.
func panel_of(id: String) -> Control:
	return editor.get(Tools.find(id)["panel"])


## Adds every tool's panel to the tool card as a page and hides its edit switch.
func add_pages() -> void:
	for tool: Dictionary in Tools.TOOLS:
		var panel := panel_of(tool["id"])
		editor.tool_card.add_page(tool["id"], panel)
		panel.shows_edit_switch = false
		if "edit_toggle" in panel:
			panel.edit_toggle.visible = false


## Opens tool `id` (closing any other), turning its map editing on.
func open(id: String) -> void:
	if editor.tool_card.open_id == id:
		return
	busy = true
	_set_editing(editor.tool_card.open_id, false)
	editor.tool_card.show_tool(Tools.find(id))
	editor.tool_dock.show_open(id)
	_set_editing(id, true)
	busy = false
	editor.refresh()


## Closes the open tool, turning its map editing off.
func close() -> void:
	if editor.tool_card.open_id == "":
		return
	busy = true
	_set_editing(editor.tool_card.open_id, false)
	editor.tool_card.close()
	editor.tool_dock.show_open("")
	busy = false
	editor.refresh()


## Opens tool `id`, or closes it when it is already open (dock icon pressed again).
func toggle(id: String) -> void:
	if editor.tool_card.open_id == id:
		close()
	else:
		open(id)


## Turns tool `id`'s map editing on or off, if it has any.
func _set_editing(id: String, on: bool) -> void:
	if id == "":
		return
	var panel := panel_of(id)
	if panel.has_method("set_editing"):
		panel.set_editing(on)


## The tool owning the current selection, or "" with nothing selected.
func selection_tool() -> String:
	var e := editor
	var owners := [
		["line", e.line_panel.selected_point != ""],
		["pit", e.pit_panel.selected_handle != ""],
		["profile", e.profile_panel.selected_slice != ""],
		["areas", e.runoff_panel.selected_area != "" or e.runoff_panel.selected_handle != ""],
		["elevation", e.elevation_panel.selected_point != ""],
		["terrain", e.terrain_panel.selected_point != ""],
		["kerbs", e.kerb_panel.selected_kerb != ""],
		["walls", e.wall_panel.selected_wall != ""],
		["timing", e.sector_panel.selected_line != ""],
		["grid", e.grid_panel.selected_kind != ""],
		["elements", e.session.selected() >= 0],
	]
	for owner: Array in owners:
		if owner[1]:
			return owner[0]
	return ""


## Text that changes whenever the selection does (what is selected, not where).
func selection_key() -> String:
	var e := editor
	return "|".join([e.session.selected(), e.line_panel.selected_point, e.pit_panel.selected_handle,
		e.profile_panel.selected_slice, e.runoff_panel.selected_area, e.runoff_panel.selected_handle,
		e.elevation_panel.selected_point, e.terrain_panel.selected_point, e.kerb_panel.selected_kerb,
		e.wall_panel.selected_wall, e.sector_panel.selected_line, e.grid_panel.selected_kind,
		e.grid_panel.selected_index])


## After a new selection: while a tool is open, switches to the selection's tool.
func follow_selection() -> void:
	var owner := selection_tool()
	if busy or editor.tool_card.open_id == "" or owner == "" or owner == editor.tool_card.open_id:
		return
	open(owner)
