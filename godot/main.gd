## The editor window (VIZ-12, C+ design): the menu bar on top, then the whole-track
## cards, the map with its view column, and the selection's inspector. Every edit
## goes to the shared TrackSession, then every panel and the view refresh from it,
## so all edits are live.
extends Control

const MapViewScript := preload("res://ui/grid_view.gd")
const FileActions := preload("res://ui/file_actions.gd")
const ElementList := preload("res://ui/element_list.gd")
const ElementPanel := preload("res://ui/element_panel.gd")
const LayoutPanel := preload("res://ui/layout_panel.gd")
const PhotoPanel := preload("res://ui/photo_panel.gd")
const LinePanel := preload("res://ui/line_panel.gd")
const PitPanel := preload("res://ui/pit_panel.gd")
const PitInspector := preload("res://ui/pit_inspector.gd")
const RunoffPanel := preload("res://ui/runoff_panel.gd")
const RunoffInspector := preload("res://ui/runoff_inspector.gd")
const ElevationPanel := preload("res://ui/elevation_panel.gd")
const ProfilePanel := preload("res://ui/profile_panel.gd")
const ProfileInspector := preload("res://ui/profile_inspector.gd")
const TerrainPanel := preload("res://ui/terrain_panel.gd")
const TerrainInspector := preload("res://ui/terrain_inspector.gd")
const WallPanel := preload("res://ui/wall_panel.gd")
const WallInspector := preload("res://ui/wall_inspector.gd")
const KerbPanel := preload("res://ui/kerb_panel.gd")
const GridPanel := preload("res://ui/grid_panel.gd")
const KerbInspector := preload("res://ui/kerb_inspector.gd")
const SectorPanel := preload("res://ui/sector_panel.gd")
const ExportPanel := preload("res://ui/export_panel.gd")
const EditorTheme := preload("res://ui/editor_theme.gd")
const Preferences := preload("res://ui/preferences.gd")
const AppState := preload("res://ui/app_state.gd")
const MapArea := preload("res://ui/map_area.gd")
const MenuBarScript := preload("res://ui/shell/menu_bar.gd")
const ViewColumn := preload("res://ui/shell/view_column.gd")
const PreferencesDialog := preload("res://ui/shell/preferences_dialog.gd")
const EditorCommands := preload("res://ui/shell/editor_commands.gd")
const ExportTargets := preload("res://ui/shell/export_targets.gd")
const HelpDialogs := preload("res://ui/shell/help_dialogs.gd")

## Width of the left column (whole-track panels) and of the right inspector, pixels.
const PANEL_WIDTH := 360.0
const INSPECTOR_WIDTH := 360.0
## Padding around each column's content, pixels.
const COLUMN_PADDING := 20
## Gap between the canvas edge and the floating view column, pixels.
const FLOAT_MARGIN := 12
## Size of the export settings dialog, pixels.
const EXPORT_DIALOG_SIZE := Vector2i(420, 560)
## The menu bar's status: the file, then the last export (when there was one).
const STATUS_TEXT := "%s"
const STATUS_EXPORT_TEXT := "%s  ·  %s to %s"
## Added to the status while live re-export is on.
const STATUS_LIVE_TEXT := "  ·  live re-export"
## Colour of error messages.
const ERROR_COLOUR := EditorTheme.COLOUR_ERROR
## Shown in the inspector while nothing is selected.
const EMPTY_INSPECTOR_TEXT := "Select an element in the list or on the map, a pit lane part, a profile slice, a drivable area, a terrain point, a kerb or a wall, to edit it."

var session := TrackSession.new()
var view: Control = MapViewScript.new()
## The map and the 3D preview, with the switch between them.
var map_area: VBoxContainer = MapArea.new()
var file_actions: VBoxContainer = FileActions.new()
var element_list: VBoxContainer = ElementList.new()
var element_panel: VBoxContainer = ElementPanel.new()
var layout_panel: VBoxContainer = LayoutPanel.new()
var photo_panel: VBoxContainer = PhotoPanel.new()
var line_panel: VBoxContainer = LinePanel.new()
var pit_panel: VBoxContainer = PitPanel.new()
var pit_inspector: VBoxContainer = PitInspector.new()
var runoff_panel: VBoxContainer = RunoffPanel.new()
var runoff_inspector: VBoxContainer = RunoffInspector.new()
var elevation_panel: VBoxContainer = ElevationPanel.new()
var profile_panel: VBoxContainer = ProfilePanel.new()
var profile_inspector: VBoxContainer = ProfileInspector.new()
var terrain_panel: VBoxContainer = TerrainPanel.new()
var terrain_inspector: VBoxContainer = TerrainInspector.new()
var wall_panel: VBoxContainer = WallPanel.new()
var wall_inspector: VBoxContainer = WallInspector.new()
var kerb_panel: VBoxContainer = KerbPanel.new()
var grid_panel: VBoxContainer = GridPanel.new()
var kerb_inspector: VBoxContainer = KerbInspector.new()
var sector_panel: VBoxContainer = SectorPanel.new()
var export_panel: VBoxContainer = ExportPanel.new()
var status := Label.new()
## The menu bar, the view column over the canvas, and the dialogs it opens.
var menu_bar: PanelContainer = MenuBarScript.new()
var view_column: PanelContainer = ViewColumn.new()
var preferences_dialog: AcceptDialog = PreferencesDialog.new()
var export_dialog := AcceptDialog.new()
## Every command (menus, shortcuts); built in _ready.
var commands: RefCounted
## Ends the app after File > Quit; tests swap it so the test run keeps going.
var end_app := func() -> void: get_tree().quit()
## The export module File > Export uses (ui/shell/export_targets.gd).
var export_target: RefCounted = ExportTargets.all()[0]
## The right-hand inspector column's cards, and its empty-state hint.
var inspector_hint := Label.new()
var element_card: PanelContainer
var pit_card: PanelContainer
var runoff_card: PanelContainer
var profile_card: PanelContainer
var terrain_card: PanelContainer
var wall_card: PanelContainer
var kerb_card: PanelContainer
## The kind menu shown by the view's + buttons, and which end it adds to.
var end_menu := PopupMenu.new()
## Remembered choices and the saved app state; null when persistence is off (tests).
var prefs: RefCounted
var app_state: Node
var _add_at_start := false


func _ready() -> void:
	if AppState.enabled:
		prefs = Preferences.new()
		prefs.load_file()
		file_actions.prefs = prefs
		export_target = ExportTargets.by_id(prefs.get_text(Preferences.KEY_EXPORT_TARGET))
		export_panel.prefs = prefs
		photo_panel.prefs = prefs
	pit_inspector.pit_panel = pit_panel
	runoff_inspector.runoff_panel = runoff_panel
	profile_inspector.profile_panel = profile_panel
	terrain_inspector.terrain_panel = terrain_panel
	wall_inspector.wall_panel = wall_panel
	kerb_inspector.kerb_panel = kerb_panel
	_build_ui()
	preferences_dialog.setup(prefs)
	for panel in panels():
		panel.setup(session)
		panel.edited.connect(on_edited)
		panel.selection_changed.connect(refresh)
		panel.failed.connect(show_error)
	file_actions.fit_requested.connect(view.fit)
	export_panel.exported.connect(on_exported)
	commands = EditorCommands.build(self)
	menu_bar.build(commands)
	menu_bar.search_pressed.connect(show_shortcuts)
	view_column.chosen.connect(func(which: int) -> void: map_area.show_view(which))
	map_area.view_changed.connect(view_column.show_current)
	view.session = session
	view.element_picked.connect(pick)
	view.end_pressed.connect(show_end_menu)
	view.line_point_picked.connect(line_panel.select_point)
	view.line_point_moved.connect(line_panel.move_point)
	view.line_tapped.connect(line_panel.add_point)
	view.pit_handle_picked.connect(pick_pit_handle)
	view.pit_handle_moved.connect(pit_panel.move_handle)
	view.pit_tapped.connect(pit_panel.add_blend_point)
	view.start_line_moved.connect(move_start_line)
	view.runoff_handle_picked.connect(pick_runoff.bind(true))
	view.runoff_area_picked.connect(pick_runoff.bind(false))
	view.runoff_handle_moved.connect(runoff_panel.move_handle)
	view.runoff_tapped.connect(runoff_panel.tapped)
	view.profile_slice_picked.connect(pick_profile_slice)
	view.profile_slice_moved.connect(profile_panel.move_slice)
	view.profile_tapped.connect(profile_panel.add_slice)
	view.terrain_point_picked.connect(pick_terrain_point)
	view.terrain_point_moved.connect(terrain_panel.move_point)
	view.terrain_tapped.connect(terrain_panel.add_point)
	view.wall_picked.connect(pick_wall)
	view.wall_handle_moved.connect(wall_panel.move_handle)
	view.wall_tapped.connect(wall_panel.tapped)
	view.kerb_picked.connect(pick_kerb)
	view.kerb_end_moved.connect(kerb_panel.move_end)
	view.kerb_tapped.connect(kerb_panel.add_kerb)
	view.sector_picked.connect(pick_sector)
	view.sector_moved.connect(sector_panel.move_line)
	view.sector_tapped.connect(sector_panel.add_line)
	view.marker_picked.connect(pick_marker)
	view.marker_moved.connect(grid_panel.move_marker)
	view.marker_tapped.connect(grid_panel.add_marker)
	view.photo_drag_started.connect(photo_panel.begin_drag)
	view.photo_dragged.connect(photo_panel.drag_to)
	view.photo_drag_ended.connect(photo_panel.end_drag)
	view.photo_marked.connect(photo_panel.add_mark)
	map_area.preview.elevation_picked.connect(elevation_panel.select_point)
	map_area.preview.elevation_added.connect(elevation_panel.point_added)
	map_area.preview.elevation_edited.connect(elevation_panel.point_dragged)
	map_area.elevation.point_picked.connect(elevation_panel.select_point)
	map_area.elevation.point_added.connect(elevation_panel.point_added)
	map_area.elevation.point_edited.connect(elevation_panel.point_dragged)
	map_area.elevation.element_picked.connect(pick)
	map_area.preview.runoff_picked.connect(pick_runoff.bind(true))
	map_area.preview.runoff_edited.connect(on_edited)
	_restore_state()
	refresh()


## Opens with the state the app was closed in (track, map view, window), and keeps saving it.
func _restore_state() -> void:
	if not AppState.enabled:
		return
	app_state = AppState.create(session, prefs, view, get_window())
	add_child(app_state)
	if not app_state.restore():
		view.fit()


## The side panels, top to bottom.
func panels() -> Array:
	return [file_actions, element_list, element_panel, layout_panel, photo_panel, line_panel, grid_panel, pit_panel, pit_inspector, profile_panel, profile_inspector, runoff_panel, runoff_inspector, elevation_panel, terrain_panel, terrain_inspector, kerb_panel, kerb_inspector, wall_panel, wall_inspector, sector_panel, export_panel]


func _build_ui() -> void:
	theme = EditorTheme.build()
	var backdrop := ColorRect.new()
	backdrop.color = EditorTheme.COLOUR_SIDEBAR
	backdrop.set_anchors_preset(Control.PRESET_FULL_RECT)
	add_child(backdrop)
	var rows := VBoxContainer.new()
	rows.set_anchors_preset(Control.PRESET_FULL_RECT)
	rows.add_theme_constant_override("separation", 0)
	add_child(rows)
	rows.add_child(menu_bar)
	var split := HBoxContainer.new()
	split.size_flags_vertical = Control.SIZE_EXPAND_FILL
	split.add_theme_constant_override("separation", 0)
	rows.add_child(split)
	split.add_child(_build_left_column())
	split.add_child(_build_canvas())
	split.add_child(_build_inspector())
	for kind in TrackSession.kind_names():
		end_menu.add_item(kind.capitalize())
	end_menu.index_pressed.connect(add_at_end_menu)
	add_child(end_menu)
	# File actions have no controls; they hold the open and save dialogs.
	add_child(file_actions)
	add_child(preferences_dialog)
	_build_export_dialog()


## The canvas: the map area filling it, and the view column floating top-right.
func _build_canvas() -> Control:
	var canvas := Control.new()
	canvas.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	canvas.clip_contents = true
	map_area.setup(view)
	map_area.set_anchors_preset(Control.PRESET_FULL_RECT)
	canvas.add_child(map_area)
	view_column.set_anchors_and_offsets_preset(Control.PRESET_TOP_RIGHT, Control.PRESET_MODE_MINSIZE, FLOAT_MARGIN)
	view_column.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	canvas.add_child(view_column)
	return canvas


## File > Export settings: the export card (track id, folder, live re-export) in a dialog.
func _build_export_dialog() -> void:
	export_dialog.title = "Export settings"
	export_dialog.ok_button_text = "Done"
	export_dialog.size = EXPORT_DIALOG_SIZE
	export_dialog.add_child(export_panel)
	add_child(export_dialog)


## The left column: status, then the whole-track cards.
func _build_left_column() -> Control:
	var side := _column(PANEL_WIDTH)
	status.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	status.visible = false
	side.add_child(status)
	for panel in [element_list, layout_panel, photo_panel, line_panel, grid_panel, pit_panel, profile_panel, runoff_panel, elevation_panel, terrain_panel, kerb_panel, wall_panel, sector_panel]:
		side.add_child(card(panel))
	return scroll_of(side)


## The right column: the selected element's card, the pit selection's card, or a hint when neither is selected.
func _build_inspector() -> Control:
	var side := _column(INSPECTOR_WIDTH)
	element_card = card(element_panel)
	element_card.visible = false
	side.add_child(element_card)
	pit_card = card(pit_inspector)
	pit_card.visible = false
	side.add_child(pit_card)
	runoff_card = card(runoff_inspector)
	runoff_card.visible = false
	side.add_child(runoff_card)
	profile_card = card(profile_inspector)
	profile_card.visible = false
	side.add_child(profile_card)
	terrain_card = card(terrain_inspector)
	terrain_card.visible = false
	side.add_child(terrain_card)
	wall_card = card(wall_inspector)
	wall_card.visible = false
	side.add_child(wall_card)
	kerb_card = card(kerb_inspector)
	kerb_card.visible = false
	side.add_child(kerb_card)
	inspector_hint.text = EMPTY_INSPECTOR_TEXT
	inspector_hint.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	inspector_hint.add_theme_color_override("font_color", EditorTheme.COLOUR_TEXT_MUTED)
	side.add_child(inspector_hint)
	return scroll_of(side)


## The scroll container of a column made by `_column` (box -> margin -> scroll).
static func scroll_of(column_box: Control) -> Control:
	return column_box.get_parent().get_parent()


## A scrolling column of the given width; returns the VBox to fill (its parent is the column).
func _column(width: float) -> VBoxContainer:
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.x = width
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	var margin := MarginContainer.new()
	margin.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for side_name in ["left", "right", "top", "bottom"]:
		margin.add_theme_constant_override("margin_" + side_name, COLUMN_PADDING)
	scroll.add_child(margin)
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation", EditorTheme.SPACING_SECTION)
	margin.add_child(box)
	return box


## Wraps a panel in a rounded card; the card is hidden whenever the panel is.
static func card(panel: Control) -> PanelContainer:
	var wrapper := PanelContainer.new()
	wrapper.theme_type_variation = EditorTheme.CARD_VARIATION
	wrapper.add_child(panel)
	return wrapper


## Shows each inspector card only while its panel has a selection to show, the hint otherwise.
func sync_inspector() -> void:
	element_card.visible = element_panel.visible
	pit_card.visible = pit_inspector.visible
	profile_card.visible = profile_inspector.visible
	runoff_card.visible = runoff_inspector.visible
	terrain_card.visible = terrain_inspector.visible
	kerb_card.visible = kerb_inspector.visible
	wall_card.visible = wall_inspector.visible
	inspector_hint.visible = not (element_panel.visible or pit_inspector.visible or profile_inspector.visible or runoff_inspector.visible or terrain_inspector.visible or kerb_inspector.visible or wall_inspector.visible)


## After a successful edit: clear old errors, refresh everything, and schedule a live export.
func on_edited() -> void:
	show_status("", false)
	refresh()
	if app_state != null:
		app_state.schedule()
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
	sync_inspector()
	sync_line_view()
	sync_pit_view()
	sync_runoff_view()
	sync_profile_view()
	sync_terrain_view()
	sync_wall_view()
	sync_kerb_view()
	sync_sector_view()
	sync_grid_view()
	sync_photo_view()
	sync_elevation_view()
	view.show_session(session)
	map_area.show_session(session)
	refresh_menu_status()


## Shows the file name and the last export (with live re-export) on the menu bar.
func refresh_menu_status() -> void:
	var text := STATUS_TEXT % file_actions.file_name()
	if export_panel.export_status.visible:
		text = STATUS_EXPORT_TEXT % [file_actions.file_name(), export_panel.export_status.text, export_target.label()]
	if export_panel.live.button_pressed:
		text += STATUS_LIVE_TEXT
	menu_bar.set_status(text)


## After an export: the message in the status line, and the menu bar's export state.
func on_exported(ok: bool, message: String) -> void:
	show_status(message, not ok)
	refresh_menu_status()


## File > Export to <target> (Ctrl+E): exports with the current target. Returns
## false, with the reason shown, when the export could not start.
func export_track() -> bool:
	var started: bool = export_target.start_export(export_panel)
	refresh_menu_status()
	return started


## File > Export to > `target_id`: makes it the current target, remembers it and exports.
func export_with(target_id: String) -> bool:
	export_target = ExportTargets.by_id(target_id)
	if prefs != null:
		prefs.set_text(Preferences.KEY_EXPORT_TARGET, export_target.id())
	commands.find("export").label = EditorCommands.EXPORT_TO_TEXT % export_target.label()
	return export_track()


## File > Export settings...
func show_export_settings() -> void:
	export_dialog.popup_centered()


## File > Preferences... (Ctrl+,)
func show_preferences() -> void:
	preferences_dialog.popup_centered()


## Help > Keyboard shortcuts, listed from the command list.
func show_shortcuts() -> void:
	var dialog := HelpDialogs.shortcuts_dialog(commands)
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	dialog.popup_centered()


## Help > About.
func show_about() -> void:
	var dialog := HelpDialogs.about_dialog()
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	dialog.popup_centered()


## File > Quit (Ctrl+Q): closes the way the window's close button does, so the app's
## state is saved first.
func quit() -> void:
	get_tree().root.propagate_notification(NOTIFICATION_WM_CLOSE_REQUEST)
	end_app.call()


## View > Fit view (F): fits whichever view is showing.
func fit_view() -> void:
	if map_area.current == MapArea.View.ELEVATION:
		map_area.elevation.fit()
	else:
		view.fit()


## Edit > Deselect: clears every map selection.
func deselect() -> void:
	pick(-1)


## Passes the line panel's editing state (points shown, selection, adding) to the view.
func sync_line_view() -> void:
	view.line_editing = line_panel.editing()
	view.line_selected = line_panel.selected_point
	view.line_adding = line_panel.adding()


## Passes the pit panel's editing state (handles shown, selection, adding) to the view.
func sync_pit_view() -> void:
	view.pit_editing = pit_panel.editing()
	view.pit_selected = pit_panel.selected_handle
	view.pit_adding = pit_panel.adding()


## Passes the Road profile card's editing state (bars shown, selection, adding) to the view.
func sync_profile_view() -> void:
	view.profile_editing = profile_panel.editing()
	view.profile_selected = profile_panel.selected_slice
	view.profile_adding = profile_panel.adding()


## Passes the drivable areas panel's editing state (handles shown, selection, adding) to the
## map, and the editing state and selection to the 3D preview's knobs.
func sync_runoff_view() -> void:
	view.runoff_editing = runoff_panel.editing()
	view.runoff_area = runoff_panel.selected_area
	view.runoff_selected = runoff_panel.selected_handle
	view.runoff_adding = runoff_panel.adding()
	map_area.preview.runoff_editing = runoff_panel.editing()
	map_area.preview.runoff_selected = runoff_panel.selected_handle


## Passes the Land terrain card's editing state (points shown, selection, adding) to the view.
func sync_terrain_view() -> void:
	view.terrain_editing = terrain_panel.editing()
	view.terrain_selected = terrain_panel.selected_point
	view.terrain_adding = terrain_panel.adding()


## Passes the Walls card's editing state (handles shown, selection, adding) to the view.
func sync_wall_view() -> void:
	view.wall_editing = wall_panel.editing()
	view.wall_selected = wall_panel.selected_wall
	view.wall_adding = wall_panel.adding()
	view.wall_first = wall_panel.first_point
	view.wall_has_first = wall_panel.has_first_point
## Passes the Kerbs card's editing state (ends shown, selection, adding) to the view.
func sync_kerb_view() -> void:
	view.kerb_editing = kerb_panel.editing()
	view.kerb_selected = kerb_panel.selected_kerb
	view.kerb_adding = kerb_panel.adding()


## Passes the Timing card's editing state (handles shown, selection, adding) to the view.
func sync_sector_view() -> void:
	view.sector_editing = sector_panel.editing()
	view.sector_selected = sector_panel.selected_line
	view.sector_adding = sector_panel.adding()


## Passes the Grid and pits card's marker editing state (handles shown, selection, adding) to the view.
func sync_grid_view() -> void:
	view.marker_editing = grid_panel.editing()
	view.marker_selected_kind = grid_panel.selected_kind
	view.marker_selected_index = grid_panel.selected_index
	view.marker_adding = grid_panel.adding_kind() != ""


## Passes the Background photo card's state (frame and handles shown, marking, marks) to the view.
func sync_photo_view() -> void:
	view.photo_editing = photo_panel.editing()
	view.photo_marking = photo_panel.marking()
	view.photo_marks = photo_panel.marks


## Passes the elevation card's editing state to the 3D preview and the Elevation view.
## Turning editing on opens the 3D preview unless the Elevation view is showing, since
## points are edited in either.
func sync_elevation_view() -> void:
	var preview: SubViewportContainer = map_area.preview
	var starting: bool = elevation_panel.editing() and not preview.elevation_editing
	if starting and map_area.current != MapArea.View.ELEVATION:
		map_area.show_preview(true)
	preview.elevation_editing = elevation_panel.editing()
	preview.elevation_adding = elevation_panel.adding()
	preview.elevation_selected = elevation_panel.selected_point
	map_area.elevation.adding = elevation_panel.adding()
	map_area.elevation.selected_point = elevation_panel.selected_point


## Selects the element clicked in the view (or clears the selection); it replaces any pit,
## slice or terrain point selection.
func pick(index: int) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	wall_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	session.select(index)
	refresh()


## Selects pit handle `id` clicked in the view; it replaces any slice or drivable area selection.
func pick_pit_handle(id: String) -> void:
	profile_panel.clear_selection()
	runoff_panel.clear_selection()
	wall_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	pit_panel.select_handle(id)


## Selects profile slice `id` clicked in the view; it replaces any pit or drivable area selection.
func pick_profile_slice(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	terrain_panel.clear_selection()
	wall_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	profile_panel.select_slice(id)


## Selects a terrain point clicked in the view; it replaces any pit, drivable area or slice selection.
func pick_terrain_point(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	wall_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	terrain_panel.select_point(id)


## Selects kerb `id` clicked in the view; it replaces any other map selection.
func pick_kerb(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	wall_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	kerb_panel.select_kerb(id)


## Selects wall `id` clicked in the view; it replaces any pit, area, slice, terrain point or kerb selection.
func pick_wall(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	wall_panel.select_wall(id)


## Selects sector line `id` clicked in the view; it replaces any other map selection.
func pick_sector(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	kerb_panel.clear_selection()
	wall_panel.clear_selection()
	grid_panel.clear_selection()
	sector_panel.select_line(id)


## Selects grid slot or pit box `index` of `kind` clicked in the view; it replaces any other map selection.
func pick_marker(kind: String, index: int) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	kerb_panel.clear_selection()
	wall_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	grid_panel.select_marker(kind, index)


## Selects a drivable area handle (`is_handle`) or a whole area clicked in the view; it
## replaces any pit or slice selection.
func pick_runoff(id: String, is_handle: bool) -> void:
	pit_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	wall_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	if is_handle:
		runoff_panel.select_handle(id)
	else:
		runoff_panel.select_area(id)


## Slides the start line to the point on the start/finish straight nearest map position `at`.
func move_start_line(at: Vector2) -> bool:
	var error: String = session.drag_start_line(at)
	if error != "":
		show_error(error)
		return false
	on_edited()
	return true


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
	if handle_shortcut(key):
		get_viewport().set_input_as_handled()


## Runs the command whose key `key` is (menus show the same keys). Returns the
## command's own result when it gives one (false: nothing to do), true otherwise,
## and false when no command has that key.
func handle_shortcut(key: InputEventKey) -> bool:
	var entry: RefCounted = commands.matching(key)
	if entry == null:
		return false
	var result: Variant = entry.action.call()
	return result if result is bool else true


## Edit > Delete selected (Delete): removes the selected racing line point, else the
## selected pit blend point or body element, else the selected profile point or slice,
## else the selected drivable area point (or area), else the selected elevation point,
## else the selected terrain point, kerb, wall, sector line, grid slot or pit box, else
## the selected element. Returns true if something was removed.
func delete_selected() -> bool:
	if line_panel.selected_point != "":
		return line_panel.remove_selected()
	if pit_panel.can_remove_selected():
		return pit_panel.remove_selected()
	if profile_panel.selected_slice != "":
		return profile_inspector.remove_selected()
	if runoff_panel.can_remove_selected():
		return runoff_panel.remove_selected()
	if elevation_panel.selected_point != "":
		return elevation_panel.remove_selected()
	if terrain_panel.selected_point != "":
		return terrain_panel.remove_selected()
	if kerb_panel.selected_kerb != "":
		return kerb_panel.remove_selected()
	if wall_panel.selected_wall != "":
		return wall_panel.remove_selected()
	if sector_panel.selected_line != "":
		return sector_panel.remove_selected()
	if grid_panel.selected_kind != "":
		return grid_panel.remove_selected()
	if session.selected() >= 0:
		return element_list.delete_selected()
	return false
