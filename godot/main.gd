## The editor window (VIZ-12, C+ design): the menu bar on top and the map filling
## the rest, with floating parts over it: the view column (top right), the open
## tool's card (top left), the tool dock (bottom centre) and the selection's
## inspector beside the selected object. Every edit
## goes to the shared TrackSession, then every panel and the view refresh from it,
## so all edits are live.
extends Control

const MapViewScript := preload("res://ui/structure_view.gd")
const FileActions := preload("res://ui/file_actions.gd")
const ElementList := preload("res://ui/element_list.gd")
const ElementPanel := preload("res://ui/element_panel.gd")
const LayoutPanel := preload("res://ui/layout_panel.gd")
const ProblemsPanel := preload("res://ui/problems_panel.gd")
const TrackCard := preload("res://ui/track_card.gd")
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
const CurveInspector := preload("res://ui/curve_inspector.gd")
const WallPanel := preload("res://ui/wall_panel.gd")
const WallInspector := preload("res://ui/wall_inspector.gd")
const EdgePanel := preload("res://ui/edge_panel.gd")
const TreePanel := preload("res://ui/tree_panel.gd")
const TreeInspector := preload("res://ui/tree_inspector.gd")
const StructurePanel := preload("res://ui/structure_panel.gd")
const StructureInspector := preload("res://ui/structure_inspector.gd")
const MapLayers := preload("res://ui/map_layers.gd")
const LayersPopover := preload("res://ui/shell/layers_popover.gd")
const MapLayersChip := preload("res://ui/shell/map_layers_chip.gd")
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
const ExportDialog := preload("res://ui/shell/export_dialog.gd")
const ExportPresets := preload("res://ui/shell/export_presets.gd")
const PolishRequest := preload("res://ui/shell/polish_request.gd")
const PolishPipelineRunner := preload("res://ui/shell/polish_pipeline_runner.gd")
const BlenderStatusReader := preload("res://ui/shell/blender_status_reader.gd")
const PolishConsole := preload("res://ui/shell/polish_console.gd")
const HelpDialogs := preload("res://ui/shell/help_dialogs.gd")
const GlobalDialog := preload("res://ui/shell/global_dialog.gd")
const ToolDock := preload("res://ui/shell/tool_dock.gd")
const ToolCard := preload("res://ui/shell/tool_card.gd")
const ToolSwitcher := preload("res://ui/shell/tool_switcher.gd")
const Tools := preload("res://ui/shell/tools.gd")
const FloatingInspector := preload("res://ui/shell/floating_inspector.gd")
const CommandPalette := preload("res://ui/shell/command_palette.gd")
const PaletteItems := preload("res://ui/shell/palette_items.gd")
const Units := preload("res://ui/units.gd")
const StatusToast := preload("res://ui/shell/status_toast.gd")

## Gap between the canvas edge and the floating parts, pixels.
const FLOAT_MARGIN := 12
## How far under the status line the problems card sits, pixels.
const PROBLEMS_TOP_OFFSET := 56
## Shown when the wheel button is pressed on a track with no racing line to drive.
const NO_LINE_TEXT := "Drive mode needs a racing line: the track has none yet."
## The dock sits this far above the canvas bottom, clear of the map's controls hint, pixels.
const DOCK_LIFT := 34
## Size of the track details dialog, pixels.
const DETAILS_DIALOG_SIZE := Vector2i(440, 720)
## Added to a polished export's refusal: the way to export without Blender.
const QUICK_HINT_TEXT := " Use File > Quick AC export (no Blender) to write the track directly."
## The menu bar's status: the file, then the last export (when there was one).
const STATUS_TEXT := "%s"
## Put before the file name while there are edits not saved yet (U-28).
const UNSAVED_MARK := "● "
## The notice after a save; %s is the file name.
const SAVED_TEXT := "Saved %s"
## The notice when the saved presets file could not be read; %s says what happened.
const PRESET_NOTE_TEXT := "Saved presets: %s"
const STATUS_EXPORT_TEXT := "%s  ·  %s to %s"
## Added to the status while live re-export is on.
const STATUS_LIVE_TEXT := "  ·  live re-export"
## Colour of error messages.
const ERROR_COLOUR := EditorTheme.COLOUR_ERROR

var session := TrackSession.new()
var view: Control = MapViewScript.new()
## The map and the 3D preview, with the switch between them.
var map_area: VBoxContainer = MapArea.new()
var file_actions: VBoxContainer = FileActions.new()
var element_list: VBoxContainer = ElementList.new()
var element_panel: VBoxContainer = ElementPanel.new()
var layout_panel: VBoxContainer = LayoutPanel.new()
## Lists what would stop an export, in a card under the status line (T-256, T-258).
var problems_panel: VBoxContainer = ProblemsPanel.new()
var problems_card := PanelContainer.new()
## The Track tool's page: the track settings above the elements list (T-100).
var track_card: VBoxContainer = TrackCard.new()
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
var curve_inspector: VBoxContainer = CurveInspector.new()
var wall_panel: VBoxContainer = WallPanel.new()
var wall_inspector: VBoxContainer = WallInspector.new()
var edge_panel: VBoxContainer = EdgePanel.new()
var tree_panel: VBoxContainer = TreePanel.new()
var tree_inspector: VBoxContainer = TreeInspector.new()
var structure_panel: VBoxContainer = StructurePanel.new()
var structure_inspector: VBoxContainer = StructureInspector.new()
var kerb_panel: VBoxContainer = KerbPanel.new()
var grid_panel: VBoxContainer = GridPanel.new()
var kerb_inspector: VBoxContainer = KerbInspector.new()
var sector_panel: VBoxContainer = SectorPanel.new()
var export_panel: VBoxContainer = ExportPanel.new()
## The floating card the status line sits in, at the top centre of the canvas. It clears
## itself after a few seconds, has a close button and keeps a history (B-05).
var status_card: PanelContainer = StatusToast.new()
## The status line's text, inside the card.
var status: Label = status_card.label
## The canvas under the menu bar, the tool dock, the open tool's card and the inspector.
var canvas := Control.new()
var tool_dock: PanelContainer = ToolDock.new()
var tool_card: PanelContainer = ToolCard.new()
var inspector: PanelContainer = FloatingInspector.new()
## The Ctrl+K command palette.
var palette: PopupPanel = CommandPalette.new()
## Which map layers are drawn, and the popover that switches them; built in _ready.
var layers: RefCounted
var layers_popover: PopupPanel = LayersPopover.new()
## The chip in the map's corner that opens the popover; shown only with the map.
var layers_chip: PanelContainer = MapLayersChip.new()
## Opens and closes tools; built in _ready.
var tools: RefCounted
## The menu bar, the view column over the canvas, and the dialogs it opens.
var menu_bar: PanelContainer = MenuBarScript.new()
var view_column: PanelContainer = ViewColumn.new()
var preferences_dialog: AcceptDialog = PreferencesDialog.new()
var details_dialog := AcceptDialog.new()
## The global look and remembered places of the two dialogs above; built in _ready.
var preferences_place: RefCounted
var details_place: RefCounted
## File > Export (Ctrl+E): presets, outputs and destination in one dialog (TP-141).
var export_dialog: ConfirmationDialog = ExportDialog.new()
## The preset File > Export again repeats (ui/shell/export_presets.gd).
var last_preset := ExportPresets.DEFAULT
## The formats of the last export, kept for the Custom preset.
var last_formats: Array = []
## Runs a polished export: the Blender packet, then headless Blender (ground truth and kn5).
var polish_runner: RefCounted = PolishPipelineRunner.new()
## Reads Blender's state for the Export dialog and Preferences, sharing the runner's installer.
var blender_reader: RefCounted = BlenderStatusReader.new()
## The export console: the polished export's log, live.
var polish_console: Window = PolishConsole.new()
## Every command (menus, shortcuts); built in _ready.
var commands: RefCounted
## Ends the app after File > Quit; tests swap it so the test run keeps going.
var end_app := func() -> void: get_tree().quit()
## The export module File > Export uses (ui/shell/export_targets.gd).
var export_target: RefCounted = ExportTargets.all()[0]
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
		var preset_note := session.open_preset_file(ProjectSettings.globalize_path(Preferences.PRESETS_PATH))
		if preset_note != "":
			# Deferred: the status line is built later in this function.
			show_error.call_deferred(PRESET_NOTE_TEXT % preset_note)
		file_actions.prefs = prefs
		export_target = ExportTargets.by_id(prefs.get_text(Preferences.KEY_EXPORT_TARGET))
		export_panel.prefs = prefs
		last_preset = prefs.get_text(Preferences.KEY_EXPORT_PRESET, ExportPresets.DEFAULT)
		last_formats = ExportPresets.formats_from_text(prefs.get_text(Preferences.KEY_EXPORT_FORMATS))
		photo_panel.prefs = prefs
	pit_inspector.pit_panel = pit_panel
	runoff_inspector.runoff_panel = runoff_panel
	profile_inspector.profile_panel = profile_panel
	terrain_inspector.terrain_panel = terrain_panel
	curve_inspector.terrain_panel = terrain_panel
	wall_inspector.wall_panel = wall_panel
	tree_inspector.tree_panel = tree_panel
	structure_inspector.structure_panel = structure_panel
	kerb_inspector.kerb_panel = kerb_panel
	if prefs != null:
		Units.current = Units.system_from_name(prefs.get_text(Preferences.KEY_UNITS))
	layers = MapLayers.new(prefs)
	view.layers = layers
	layers_popover.setup(layers)
	layers_chip.setup(layers)
	tools = ToolSwitcher.new(self)
	_build_ui()
	for card: PanelContainer in [tool_card, inspector]:
		card.prefs = prefs
		card.restore_position()
	preferences_dialog.setup(prefs)
	preferences_place = GlobalDialog.new(preferences_dialog, "preferences", prefs)
	details_place = GlobalDialog.new(details_dialog, "export_settings", prefs)
	for panel in panels():
		panel.setup(session)
		panel.edited.connect(on_edited)
		panel.selection_changed.connect(refresh)
		panel.failed.connect(show_error)
	layout_panel.noticed.connect(show_notice)
	problems_panel.located.connect(view.center_on)
	photo_panel.noticed.connect(show_notice)
	file_actions.fit_requested.connect(view.fit)
	file_actions.saved.connect(on_saved)
	elevation_panel.fit_requested.connect(fit_view)
	export_panel.exported.connect(on_exported)
	export_dialog.bind_panel(export_panel)
	export_dialog.requested.connect(on_export_requested)
	for panel in [element_list, element_panel]:
		panel.edited.connect(follow_edit)
	commands = EditorCommands.build(self)
	menu_bar.build(commands)
	menu_bar.search_pressed.connect(show_palette)
	view_column.chosen.connect(func(which: int) -> void: map_area.show_view(which))
	layers_chip.pressed.connect(show_layers)
	view_column.drive_toggled.connect(set_driving)
	map_area.preview.drive_changed.connect(view_column.show_driving)
	tool_dock.tool_pressed.connect(tools.toggle)
	preferences_dialog.units_changed.connect(set_units)
	tool_card.close_pressed.connect(tools.close)
	inspector.close_pressed.connect(deselect)
	canvas.resized.connect(place_cards)
	map_area.view_changed.connect(view_column.show_current)
	map_area.view_changed.connect(on_view_changed)
	map_area.view_changed.connect(tools.on_view_changed)
	view.session = session
	view.element_picked.connect(pick_from_map)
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
	view.profile_slice_delete_requested.connect(profile_panel.remove_slice)
	view.terrain_point_picked.connect(pick_terrain_point)
	view.terrain_point_moved.connect(terrain_panel.move_point)
	view.terrain_tapped.connect(terrain_panel.add_point)
	view.curve_point_picked.connect(pick_terrain_curve)
	view.curve_point_moved.connect(terrain_panel.curves.move_point)
	view.curve_line_tapped.connect(terrain_panel.curves.insert_on_line)
	view.curve_tapped.connect(terrain_panel.curves.tap)
	view.wall_picked.connect(pick_wall)
	view.wall_handle_moved.connect(wall_panel.move_handle)
	view.wall_tapped.connect(wall_panel.tapped)
	view.wall_point_tapped.connect(wall_panel.point_tapped)
	view.wall_point_removed.connect(wall_panel.remove_point)
	view.edge_tapped.connect(edge_panel.tapped)
	view.edge_point_moved.connect(edge_panel.move_point)
	view.edge_point_removed.connect(edge_panel.remove_point)
	view.tree_band_picked.connect(pick_tree_band)
	view.tree_handle_moved.connect(tree_panel.move_handle)
	view.tree_tapped.connect(tree_panel.tapped)
	view.structure_picked.connect(pick_structure)
	view.structure_moved.connect(structure_panel.move_structure)
	view.structure_tapped.connect(structure_panel.add_structure)
	view.kerb_picked.connect(pick_kerb)
	view.kerb_end_moved.connect(kerb_panel.move_end)
	view.kerb_tapped.connect(kerb_panel.add_kerb)
	view.sector_picked.connect(pick_sector)
	view.sector_moved.connect(sector_panel.move_line)
	view.sector_tapped.connect(sector_panel.add_line)
	view.timing_moved.connect(sector_panel.move_timing_line)
	view.timing_tapped.connect(sector_panel.place_timing_line)
	view.start_tapped.connect(sector_panel.place_start)
	view.split_moved.connect(element_list.split_to_point)
	view.marker_picked.connect(pick_marker)
	view.marker_moved.connect(grid_panel.move_marker)
	view.marker_tapped.connect(grid_panel.add_marker)
	grid_panel.pit_lane_requested.connect(func() -> void: tools.open(Tools.PIT_ID))
	view.photo_drag_started.connect(photo_panel.begin_drag)
	view.photo_dragged.connect(photo_panel.drag_to)
	view.photo_drag_ended.connect(photo_panel.end_drag)
	view.photo_marked.connect(photo_panel.add_mark)
	view.trace_clicked.connect(photo_panel.trace.add_point)
	map_area.preview.elevation_picked.connect(elevation_panel.select_point)
	map_area.preview.elevation_added.connect(elevation_panel.point_added)
	map_area.preview.elevation_edited.connect(elevation_panel.point_dragged)
	map_area.elevation.point_picked.connect(elevation_panel.select_point)
	map_area.elevation.point_added.connect(elevation_panel.point_added)
	map_area.elevation.point_edited.connect(elevation_panel.point_dragged)
	map_area.elevation.point_delete_requested.connect(elevation_panel.remove_point)
	map_area.elevation.element_picked.connect(pick_from_map)
	map_area.preview.runoff_picked.connect(pick_runoff.bind(true))
	map_area.preview.runoff_edited.connect(on_edited)
	map_area.preview.sky_edited.connect(on_sky_edited)
	# The Selection card would cover the road and the drive hint while driving.
	map_area.preview.drive_changed.connect(inspector.set_suppressed)
	map_area.preview.terrain_point_picked.connect(pick_terrain_point)
	map_area.preview.structure_picked.connect(pick_structure)
	map_area.preview.structure_moved.connect(structure_panel.move_structure)
	map_area.preview.structure_tapped.connect(structure_panel.add_structure)
	map_area.preview.terrain_tapped.connect(terrain_panel.add_point)
	_restore_state()
	refresh()


## Opens with the state the app was closed in (track, map view, window), and keeps saving it.
func _restore_state() -> void:
	if not AppState.enabled:
		# A fresh track is not the remembered file: Save must ask where to write.
		file_actions.forget_file()
		return
	app_state = AppState.create(session, prefs, view, get_window())
	add_child(app_state)
	if not app_state.restore():
		# Nothing restored, so the track is new: never bind it to the last file's path.
		file_actions.forget_file()
		view.fit()


## The side panels, top to bottom.
func panels() -> Array:
	return [problems_panel, file_actions, element_list, element_panel, layout_panel, photo_panel, line_panel, grid_panel, pit_panel, pit_inspector, profile_panel, profile_inspector, runoff_panel, runoff_inspector, elevation_panel, terrain_panel, terrain_inspector, curve_inspector, kerb_panel, kerb_inspector, wall_panel, wall_inspector, edge_panel, tree_panel, tree_inspector, structure_panel, structure_inspector, sector_panel, export_panel]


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
	split.add_child(_build_canvas())
	for kind in TrackSession.kind_names():
		end_menu.add_item(kind.capitalize())
	end_menu.index_pressed.connect(add_at_end_menu)
	add_child(end_menu)
	# File actions have no controls; they hold the open and save dialogs.
	add_child(file_actions)
	add_child(preferences_dialog)
	add_child(palette)
	add_child(layers_popover)
	_build_details_dialog()
	polish_runner.set_session(session, func() -> String: return export_panel.track_id.text)
	polish_runner.progress.connect(on_polish_progress)
	polish_runner.finished.connect(on_polish_finished)
	polish_runner.log.connect(on_polish_log)
	blender_reader.tools = polish_runner.blender_runner.tools
	blender_reader.use_installer(polish_runner.installer)
	export_dialog.bind_blender(blender_reader)
	preferences_dialog.bind_blender(blender_reader)
	add_child(polish_console)
	add_child(export_dialog)


## The canvas: the map area filling it, with the floating parts over it.
func _build_canvas() -> Control:
	canvas.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	canvas.clip_contents = true
	map_area.setup(view)
	map_area.set_anchors_preset(Control.PRESET_FULL_RECT)
	canvas.add_child(map_area)
	_float(view_column, Control.PRESET_TOP_RIGHT)
	view_column.grow_horizontal = Control.GROW_DIRECTION_BEGIN
	_float(layers_chip, Control.PRESET_BOTTOM_LEFT)
	layers_chip.grow_vertical = Control.GROW_DIRECTION_BEGIN
	# Lifted clear of the map's controls hint along the bottom edge, like the dock.
	layers_chip.offset_top -= DOCK_LIFT
	layers_chip.offset_bottom -= DOCK_LIFT
	_float(tool_dock, Control.PRESET_CENTER_BOTTOM)
	tool_dock.grow_horizontal = Control.GROW_DIRECTION_BOTH
	tool_dock.grow_vertical = Control.GROW_DIRECTION_BEGIN
	tool_dock.offset_top -= DOCK_LIFT
	tool_dock.offset_bottom -= DOCK_LIFT
	_float(tool_card, Control.PRESET_TOP_LEFT)
	track_card.compose(layout_panel, element_list)
	tools.add_pages()
	canvas.add_child(inspector)
	for panel in [element_panel, pit_inspector, runoff_inspector, profile_inspector, terrain_inspector, curve_inspector, wall_inspector, tree_inspector, structure_inspector, kerb_inspector]:
		inspector.add_panel(panel)
	_build_status()
	_build_problems()
	return canvas


## Adds `part` to the canvas, held at `preset` with the floating margin.
func _float(part: Control, preset: Control.LayoutPreset) -> void:
	canvas.add_child(part)
	part.set_anchors_and_offsets_preset(preset, Control.PRESET_MODE_MINSIZE, FLOAT_MARGIN)


## The status line: a small floating card at the top centre, shown only with a message.
func _build_status() -> void:
	status.custom_minimum_size.x = FloatingInspector.WIDTH
	_float(status_card, Control.PRESET_CENTER_TOP)
	status_card.grow_horizontal = Control.GROW_DIRECTION_BOTH


## The problems card: a floating card under the status line, shown only while the
## track has problems (the panel hides itself, so the card follows it).
func _build_problems() -> void:
	problems_card.custom_minimum_size.x = FloatingInspector.WIDTH
	problems_card.add_child(problems_panel)
	_float(problems_card, Control.PRESET_CENTER_TOP)
	problems_card.grow_horizontal = Control.GROW_DIRECTION_BOTH
	problems_card.offset_top += PROBLEMS_TOP_OFFSET
	problems_panel.visibility_changed.connect(func() -> void: problems_card.visible = problems_panel.visible)
	problems_card.visible = false


## File > Track details: the track's name, place and author, and how the last export went.
func _build_details_dialog() -> void:
	details_dialog.title = "Track details"
	details_dialog.ok_button_text = "Done"
	details_dialog.size = DETAILS_DIALOG_SIZE
	# The details group makes the card taller than a small window, so it scrolls.
	var scroll := ScrollContainer.new()
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	export_panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.add_child(export_panel)
	details_dialog.add_child(scroll)
	add_child(details_dialog)


## Shows the inspector only while something is selected. It never changes the open tool.
func sync_inspector() -> void:
	inspector.keep_right = view_column.size.x + FLOAT_MARGIN
	inspector.sync()


## Puts both floating cards back inside the canvas, at the user's remembered place (the
## canvas was resized). They are anchored to the screen, never to the map, so nothing
## else moves them (B-01).
func place_cards() -> void:
	inspector.keep_right = view_column.size.x + FLOAT_MARGIN
	tool_card.place()
	inspector.place()


## After a successful edit: clear old errors, refresh everything, and schedule a live export.
func on_edited() -> void:
	show_status("", false)
	refresh()
	if app_state != null:
		app_state.schedule()
	export_panel.on_edited()


## After an edit to the sky settings in the 3D preview. They change no layout, so no panel
## or view is rebuilt; the title, the saved state and a live export follow.
func on_sky_edited() -> void:
	refresh_menu_status()
	if app_state != null:
		app_state.schedule()
	export_panel.on_edited()


## After an edit made in the Elements list or the element's inspector: refits the map
## if the selected element has run off it (U-05). The view being shown is the map's.
func follow_edit() -> void:
	view.follow_selection()


## Shows a refused edit's reason, and puts every control back to the session's real values.
func show_error(message: String) -> void:
	show_status(message, true)
	refresh()


## After a save: tells the user, since a save changes nothing on the map (U-28).
func on_saved(path: String) -> void:
	show_notice(SAVED_TEXT % path.get_file())
	# The file name becomes the saved file's only after the save, so show it now.
	refresh_menu_status()


## Shows a note about an edit that worked (not an error), such as what Auto-close added.
func show_notice(message: String) -> void:
	show_status(message, false)


## Shows a message in the status line; errors are coloured.
func show_status(message: String, is_error: bool) -> void:
	show_status_line(message, is_error)
	# Every status message also goes to the console, so it shows the status at all times.
	if not message.is_empty():
		polish_console.add(message)


## Shows a message in the status line only: for the polished export, whose runner sends
## the same message to the console through its log (adding it here too printed it twice).
func show_status_line(message: String, is_error: bool) -> void:
	# Messages from the core are metric; show them in the user's units.
	status_card.show_message(Units.convert_text(message), is_error)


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
	sync_edge_view()
	sync_tree_view()
	sync_structure_view()
	sync_kerb_view()
	sync_sector_view()
	sync_grid_view()
	sync_split_view()
	sync_photo_view()
	sync_elevation_view()
	view.show_session(session)
	map_area.show_session(session)
	refresh_menu_status()


## Shows the file name and the last export (with live re-export) on the menu bar.
func refresh_menu_status() -> void:
	var name: String = file_actions.file_name()
	if session.is_modified():
		name = UNSAVED_MARK + name
	var text := STATUS_TEXT % name
	if export_panel.export_status.visible:
		text = STATUS_EXPORT_TEXT % [name, export_panel.export_status.text, export_target.label()]
	if export_panel.live.button_pressed:
		text += STATUS_LIVE_TEXT
	menu_bar.set_status(text)


## After an export: the message in the status line, and the menu bar's export state.
func on_exported(ok: bool, message: String) -> void:
	show_status(message, not ok)
	refresh_menu_status()


## Exports with the current quick target. Returns
## false, with the reason shown, when the export could not start.
func export_track() -> bool:
	var started: bool = export_target.start_export(export_panel)
	refresh_menu_status()
	return started


## Makes `target_id` the current quick target, remembers it and exports.
func export_with(target_id: String) -> bool:
	export_target = ExportTargets.by_id(target_id)
	if prefs != null:
		prefs.set_text(Preferences.KEY_EXPORT_TARGET, export_target.id())
	return export_track()


## File > Quick AC export (no Blender): writes the Assetto Corsa track folder directly, the way
## the editor always did. It is the fallback when Blender is missing or a polished export
## fails (TP-146). It does not change the preset File > Export again repeats.
func quick_export() -> bool:
	return export_with(ExportPresets.find(ExportPresets.QUICK_AC)["target"])


## File > Export... (Ctrl+E): opens the export dialog on the last preset used.
func show_export() -> void:
	export_dialog.open_with(last_preset, last_formats)


## The export dialog was confirmed: remembers the preset, then runs the request.
func on_export_requested(request: PolishRequest) -> void:
	last_preset = request.preset
	last_formats = request.formats.duplicate()
	if prefs != null:
		prefs.set_text(Preferences.KEY_EXPORT_PRESET, last_preset)
		prefs.set_text(Preferences.KEY_EXPORT_FORMATS, ExportPresets.formats_to_text(last_formats))
	commands.find("export_again").label = EditorCommands.again_label(last_preset)
	run_request(request)


## File > Export again (Ctrl+Shift+E): repeats the last preset with no dialog, into the
## folder and track id the dialog holds. Returns false when it could not start.
func export_again() -> bool:
	var request := PolishRequest.new()
	request.preset = last_preset
	request.quick = ExportPresets.is_quick(last_preset)
	for format: String in last_formats:
		request.set_format(format, true)
	for format: String in ExportPresets.find(last_preset).get("formats", []):
		request.set_format(format, true)
	request.folder = export_panel.out_dir.text
	return run_request(request)


## Runs `request`: a quick preset through its export module, anything else as a polished
## export. Returns false, with the reason shown, when it could not start.
func run_request(request: PolishRequest) -> bool:
	if request.quick:
		return export_with(ExportPresets.find(request.preset)["target"])
	var problem := request.problem()
	if not problem.is_empty():
		show_status(problem, true)
		return false
	return on_polish_requested(request)


## A polished export was confirmed: runs it, or says why it cannot and offers the quick export.
func on_polish_requested(request: RefCounted) -> bool:
	# Blender is checked before anything starts: a missing or wrong one opens the Export
	# dialog, whose strip says why and offers the fix (TP-141 phase 2).
	if not blender_reader.read().is_ready():
		export_dialog.open_with(request.preset, request.formats)
		return false
	var reason: String = polish_runner.unavailable_reason()
	if not reason.is_empty():
		# The hint is for the status line; the console gets the reason once.
		show_status_line(reason + QUICK_HINT_TEXT, true)
		on_polish_log(reason, false)
		polish_console.open()
		return false
	# The console opens with the export so a stall can be watched. A start failure is reported
	# through the runner's `finished` signal.
	polish_console.open()
	return polish_runner.run(request)


## The polished export moved on: shows the step it is on.
func on_polish_progress(text: String, _fraction: float) -> void:
	show_status_line(text, false)


## A line of the polished export's log arrived: adds it to the console.
func on_polish_log(text: String, raw: bool) -> void:
	if raw:
		polish_console.add_raw(text)
	else:
		polish_console.add(text)


## File > Export console: shows the polished export's log.
func show_export_console() -> void:
	polish_console.open()


## File > Cancel polished export: stops the running export.
func cancel_polished_export() -> void:
	polish_runner.cancel()


## The polished export ended: shows what it wrote, or why it failed.
func on_polish_finished(ok: bool, message: String) -> void:
	show_status_line(message, not ok)
	# The status card clears itself in seconds; a failure stays readable in the console,
	# with the way out: the quick export needs no Blender.
	if not ok:
		on_polish_log(QUICK_HINT_TEXT.strip_edges(), false)
		polish_console.open()


## File > Track details...
func show_track_details() -> void:
	details_place.show()


## File > Preferences... (Ctrl+,)
func show_preferences() -> void:
	preferences_place.show()


## Help > Getting started: the build order, step by step.
func show_getting_started() -> void:
	var dialog := HelpDialogs.getting_started_dialog()
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	GlobalDialog.new(dialog, "getting_started", prefs).show()


## Help > Keyboard shortcuts, listed from the command list.
func show_shortcuts() -> void:
	var dialog := HelpDialogs.shortcuts_dialog(commands)
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	GlobalDialog.new(dialog, "shortcuts", prefs).show()


## Help > Message history: the status messages shown so far, which clear themselves.
func show_history() -> void:
	var dialog := HelpDialogs.history_dialog(status_card.log)
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	GlobalDialog.new(dialog, "history", prefs).show()


## Help > About.
func show_about() -> void:
	var dialog := HelpDialogs.about_dialog()
	dialog.confirmed.connect(dialog.queue_free)
	dialog.canceled.connect(dialog.queue_free)
	add_child(dialog)
	GlobalDialog.new(dialog, "about", prefs).show()


## File > Quit (Ctrl+Q): closes the way the window's close button does, so the app's
## state is saved first.
func quit() -> void:
	get_tree().root.propagate_notification(NOTIFICATION_WM_CLOSE_REQUEST)
	end_app.call()


## View > Fit view (F): fits whichever view is showing.
func fit_view() -> void:
	if map_area.current == MapArea.View.ELEVATION:
		map_area.elevation.fit()
	elif map_area.current == MapArea.View.PREVIEW:
		map_area.preview.frame()
	else:
		view.fit()


## Clears every selection (elements, map objects, racing line and elevation points).
func deselect() -> void:
	line_panel.select_point("")
	elevation_panel.select_point("")
	pick(-1)


## Esc (Edit > Deselect): backs out one level, first the selection, then the open
## tool (the palette and dialogs close themselves). Returns false when there was nothing to leave.
func back_out() -> bool:
	if tools.selection_tool() != "":
		deselect()
		return true
	if tool_card.open_id != "":
		tools.close()
		return true
	return false


## Preferences changed the display units: every panel shows them from now on.
func set_units(system: int) -> void:
	Units.current = system as Units.System
	refresh()


## View > Search tools and commands (Ctrl+K): the command palette over every tool,
## command and object on the track.
func show_palette() -> void:
	palette.open(PaletteItems.build(self))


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
	view.runoff_curve = runoff_panel.curve.points
	map_area.preview.runoff_editing = runoff_panel.editing()
	map_area.preview.runoff_selected = runoff_panel.selected_handle


## Passes the Land terrain card's editing state (points and curves shown, selection,
## adding, drawing) to the map view and the 3D preview's pins.
func sync_terrain_view() -> void:
	view.terrain_editing = terrain_panel.editing()
	view.terrain_selected = terrain_panel.selected_point
	view.terrain_adding = terrain_panel.adding()
	view.curve_selected = terrain_panel.curves.selected_curve
	view.curve_point_selected = terrain_panel.curves.selected_index
	view.curve_drawing = terrain_panel.drawing()
	map_area.preview.terrain_editing = terrain_panel.editing()
	map_area.preview.terrain_adding = terrain_panel.adding()
	map_area.preview.terrain_selected = terrain_panel.selected_point


## Tells the map whether road edge points show and whether clicks add one.
func sync_edge_view() -> void:
	view.edge_editing = edge_panel.editing()
	view.edge_adding = edge_panel.adding()


## Passes the Walls card's editing state (handles shown, selection, adding) to the view.
func sync_wall_view() -> void:
	view.wall_editing = wall_panel.editing()
	view.wall_selected = wall_panel.selected_wall
	view.wall_adding = wall_panel.adding()
	view.wall_point_adding = wall_panel.adding_point()
	view.wall_drawing = wall_panel.drawing()
	view.wall_draft = wall_panel.draft
	view.wall_first = wall_panel.first_point
	view.wall_has_first = wall_panel.has_first_point


## Mirrors the Trees card's state in the view (T-043).
func sync_tree_view() -> void:
	view.tree_editing = tree_panel.editing()
	view.tree_selected = tree_panel.selected_band
	view.tree_adding = tree_panel.adding()
	view.tree_first = tree_panel.first_point
	view.tree_has_first = tree_panel.has_first_point
## Mirrors the Structures card's state in the view (T-047).
func sync_structure_view() -> void:
	view.structure_editing = structure_panel.editing()
	view.structure_selected = structure_panel.selected_structure
	view.structure_adding = structure_panel.adding()
	map_area.preview.set_structure_editing(structure_panel.editing(), structure_panel.adding())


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
	view.timing_adding = sector_panel.placing_timing()
	view.start_adding = sector_panel.placing_start()


## Shows the Elements list's split marker on the map, only while the Track tool is open.
func sync_split_view() -> void:
	var open: bool = tool_card.open_id == Tools.ELEMENTS_ID
	view.set_split_marker(element_list.split_marker() if open else {})


## Passes the Grid and pits card's marker editing state (handles shown, selection, adding) to the view.
func sync_grid_view() -> void:
	view.marker_editing = grid_panel.editing()
	view.marker_selected_kind = grid_panel.selected_kind
	view.marker_selected_index = grid_panel.selected_index
	view.marker_adding = grid_panel.adding_kind() != ""


## Passes the Background photo card's state (frame and handles shown, marking, marks,
## tracing and the trace points) to the view.
func sync_photo_view() -> void:
	view.photo_editing = photo_panel.editing()
	view.photo_marking = photo_panel.marking()
	view.photo_marks = photo_panel.marks
	view.trace_active = photo_panel.trace.tracing()
	view.trace_points = photo_panel.trace.points


## Passes the elevation card's editing state to the 3D preview and the Elevation view.
## It never changes the view: the Elevation tool picks its own when it opens (tool_views.gd).
func sync_elevation_view() -> void:
	var preview: SubViewportContainer = map_area.preview
	preview.elevation_editing = elevation_panel.editing()
	preview.elevation_adding = elevation_panel.adding()
	preview.elevation_selected = elevation_panel.selected_point
	map_area.elevation.selected_point = elevation_panel.selected_point


## Selects the element clicked in the view (or clears the selection); it replaces any pit,
## slice or terrain point selection.
func pick(index: int) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	wall_panel.clear_selection()
	tree_panel.clear_selection()
	structure_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	session.select(index)
	refresh()


## A click on the road, in the map or the elevation view, that missed every object of
## the open tool. Only the Elements tool (or no tool) selects road elements; in any other
## tool the click means "none of my objects", so it clears the selection and never
## switches tool or selects across tools (B-04).
func pick_from_map(index: int) -> void:
	var open: String = tool_card.open_id
	if open == "" or open == Tools.ELEMENTS_ID:
		pick(index)
	else:
		deselect()


## Selects pit handle `id` clicked in the view; it replaces any slice or drivable area selection.
func pick_pit_handle(id: String) -> void:
	profile_panel.clear_selection()
	runoff_panel.clear_selection()
	wall_panel.clear_selection()
	tree_panel.clear_selection()
	structure_panel.clear_selection()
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
	tree_panel.clear_selection()
	structure_panel.clear_selection()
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
	tree_panel.clear_selection()
	structure_panel.clear_selection()
	kerb_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	terrain_panel.select_point(id)


## Selects point `index` of terrain curve `id` (-1 for the whole curve) clicked in the
## view; like a terrain point, it replaces any other map selection.
func pick_terrain_curve(id: String, index: int) -> void:
	pick_terrain_point("")
	terrain_panel.select_curve(id, index)


## Selects kerb `id` clicked in the view; it replaces any other map selection.
func pick_kerb(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	wall_panel.clear_selection()
	tree_panel.clear_selection()
	structure_panel.clear_selection()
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
	tree_panel.clear_selection()
	structure_panel.clear_selection()
	wall_panel.select_wall(id)


## Selects structure `id` clicked in the view; it replaces any other map selection.
func pick_structure(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	kerb_panel.clear_selection()
	wall_panel.clear_selection()
	tree_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	structure_panel.select_structure(id)


## Selects tree band `id` clicked in the view; it replaces any other map selection.
func pick_tree_band(id: String) -> void:
	structure_panel.clear_selection()
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	kerb_panel.clear_selection()
	wall_panel.clear_selection()
	sector_panel.clear_selection()
	grid_panel.clear_selection()
	tree_panel.select_band(id)


## Selects sector line `id` clicked in the view; it replaces any other map selection.
func pick_sector(id: String) -> void:
	pit_panel.clear_selection()
	runoff_panel.clear_selection()
	profile_panel.clear_selection()
	terrain_panel.clear_selection()
	kerb_panel.clear_selection()
	wall_panel.clear_selection()
	tree_panel.clear_selection()
	structure_panel.clear_selection()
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
	tree_panel.clear_selection()
	structure_panel.clear_selection()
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
	tree_panel.clear_selection()
	structure_panel.clear_selection()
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


## Opens the Layers popover above `button` (the chip's), their left edges lined up.
func show_layers(button: Button) -> void:
	layers_popover.open_above(Rect2i(Vector2i(button.get_global_rect().position), Vector2i(button.size)))


## The wheel button was switched: drive the racing line (opening the 3D preview first)
## or leave the driver's-eye view. A track without a racing line leaves the button off.
func set_driving(on: bool) -> void:
	if not on:
		map_area.preview.drive.stop()
		return
	map_area.show_view(MapArea.View.PREVIEW)
	map_area.preview.start_drive()
	view_column.show_driving(map_area.preview.drive.active)
	if not map_area.preview.drive.active:
		show_error(NO_LINE_TEXT)


## A view was shown: the Layers chip belongs to the map, and driving ends with the preview.
func on_view_changed(which: int) -> void:
	layers_chip.visible = which == MapArea.View.MAP
	if which != MapArea.View.PREVIEW:
		map_area.preview.drive.stop()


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
## else the selected terrain point or curve point, kerb, wall, tree band, structure, sector line, grid slot or pit box, else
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
	if terrain_panel.has_selection():
		return terrain_panel.remove_selected()
	if kerb_panel.selected_kerb != "":
		return kerb_panel.remove_selected()
	if wall_panel.selected_wall != "":
		return wall_panel.remove_selected()
	if tree_panel.selected_band != "":
		return tree_panel.remove_selected()
	if structure_panel.selected_structure != "":
		return structure_panel.remove_selected()
	if sector_panel.selected_line != "":
		return sector_panel.remove_selected()
	if grid_panel.selected_kind != "":
		return grid_panel.remove_selected()
	if session.selected() >= 0:
		return element_list.delete_selected()
	return false
