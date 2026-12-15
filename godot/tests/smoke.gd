## Headless smoke test: loads the extension and the main scene, builds a closed
## circuit through the editor's own controls, exports it, and checks the files. Run with:
##   godot --headless --path godot --script res://tests/smoke.gd -- <output folder>
extends SceneTree

const AppState := preload("res://ui/app_state.gd")

## The centreline sample the profile slice goes on (on the first straight).
## How far past the road a click still adds a slice, metres.
const SLICE_GRACE_M := 1.0
const SLICE_SAMPLE := 20
## Where the smoke test's hill goes, from the profile slice's sample (map metres), and its height.
const TERRAIN_OFFSET := Vector2(0, 80)
const TERRAIN_HEIGHT_M := 6.0
## Files the export must produce, relative to the track folder.
const EXPECTED := ["smoke_track.kn5", "models.ini", "map.png", "ai/fast_lane.ai", "ui/ui_track.json"]

var _failures: Array[String] = []


func _init() -> void:
	# Never read or write the real user's saved state during a test run.
	AppState.enabled = false
	# Run after the first frame so the scene is fully ready; quit on every path so CI never hangs.
	process_frame.connect(_run, CONNECT_ONE_SHOT)


func _check(ok: bool, what: String) -> void:
	if not ok:
		_failures.append(what)


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() != 1:
		printerr("usage: godot --headless --path godot --script res://tests/smoke.gd -- <output folder>")
		quit(2)
		return
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	_build_stadium(main)
	_profile(main)
	_drivable_area(main)
	_terrain(main)
	_preview_3d(main)
	_export(main, args[0])
	for failure in _failures:
		printerr("SMOKE FAIL: ", failure)
	print("SMOKE ", "FAILED" if _failures.size() > 0 else "OK")
	quit(1 if _failures.size() > 0 else 0)


## Straight, left 180, straight, left 180, then Close loop, all through the panels.
func _build_stadium(main: Control) -> void:
	var list: VBoxContainer = main.element_list
	var panel: VBoxContainer = main.element_panel
	for index in [0, 2]:
		main.pick(index)
		panel.set_auto_length(false)
		panel.set_field("lengthM", 300.0)
	list.add_at_end(TrackSession.kind_names().find("corner"))
	for index in [1, 3]:
		main.pick(index)
		panel.set_field("direction", "left")
		panel.set_field("turnDeg", 180.0)
	_check(not main.layout_panel.loop_button.disabled, "loop cannot close")
	main.layout_panel.toggle_loop()
	_check(main.session.loop_state()["closed"], "loop not closed")
	_check(main.element_list.list.item_count == 4, "list not refreshed")


## Adds a hill beside the circuit through the Land terrain card and inspector.
func _terrain(main: Control) -> void:
	var panel: VBoxContainer = main.terrain_panel
	panel.set_editing(true)
	panel.add_button.button_pressed = true
	main.refresh()
	main.view.terrain_tapped.emit(main.session.edge(TrackSession.EDGE_CENTRE)[SLICE_SAMPLE] + TERRAIN_OFFSET)
	_check(panel.selected_point != "", "terrain point not added: " + main.status.text)
	_check(main.terrain_inspector.set_height(TERRAIN_HEIGHT_M), "terrain height refused")
	_check(main.session.land_points()[0]["height"] == TERRAIN_HEIGHT_M, "terrain height not set")


## Adds a crowned profile slice on the first straight through the Road profile card and inspector.
func _profile(main: Control) -> void:
	var panel: VBoxContainer = main.profile_panel
	panel.set_editing(true)
	panel.add_button.button_pressed = true
	main.view.profile_tapped.emit(main.session.edge(TrackSession.EDGE_CENTRE)[SLICE_SAMPLE], SLICE_GRACE_M)
	_check(panel.selected_slice != "", "profile slice not added: " + main.status.text)
	_check(main.profile_inspector.set_preset("crowned"), "crowned preset refused")
	_check(main.session.profile_slices()[0]["preset"] == "crowned", "slice not crowned")
	panel.set_editing(false)


## Adds a gravel trap beside the first straight through the Drivable areas card and a
## map click, then raises its first point from the area inspector.
func _drivable_area(main: Control) -> void:
	var panel: VBoxContainer = main.runoff_panel
	panel.start_adding_area("gravel")
	main.refresh()
	var left: PackedVector2Array = main.session.edge(TrackSession.EDGE_LEFT)
	var right: PackedVector2Array = main.session.edge(TrackSession.EDGE_RIGHT)
	var i := roundi(150.0 / main.session.length_m() * (left.size() - 1))
	main.view.runoff_tapped.emit(left[i] + (left[i] - right[i]).normalized() * 20.0)
	_check(main.session.runoff_views().size() == 1, "area not added: " + main.status.text)
	main.view.runoff_handle_picked.emit(panel.selected_area + "/0")
	_check(main.runoff_inspector.visible, "area inspector not shown")
	_check(main.runoff_inspector.set_value("heightOffsetM", 1.0), "point not raised")
	var info: Dictionary = main.session.runoff_handle_info(panel.selected_handle)
	_check(is_equal_approx(info["height_offset_m"], 1.0), "height offset not set")
	# The card itself changes the area's surface (T-134).
	_check(panel.change_surface("sand"), "surface not changed from the card")
	_check(main.session.runoff_views()[0]["surface"] == "sand", "surface not sand")
	_verge_band(main, left, right)


## Adds a grass verge band on the right of the first straight with two map clicks (T-021),
## then widens it from the area inspector's width field.
func _verge_band(main: Control, left: PackedVector2Array, right: PackedVector2Array) -> void:
	var panel: VBoxContainer = main.runoff_panel
	panel.start_adding_band("grass")
	main.refresh()
	for along_m in [40.0, 110.0]:
		var i := roundi(along_m / main.session.length_m() * (left.size() - 1))
		main.view.runoff_tapped.emit(right[i] + (right[i] - left[i]).normalized() * 2.0)
	_check(main.session.runoff_views().size() == 2, "band not added: " + main.status.text)
	_check(main.runoff_inspector.visible, "band inspector not shown")
	_check(main.runoff_inspector.set_value("evenWidthM", 8.0), "band not widened: " + main.status.text)


func _export(main: Control, out_dir: String) -> void:
	var export_panel: VBoxContainer = main.export_panel
	export_panel.out_dir.text = out_dir
	export_panel.track_id.text = "smoke_track"
	_check(export_panel.export_and_wait(), "export failed: " + main.status.text)
	for file: String in EXPECTED:
		_check(FileAccess.file_exists(out_dir.path_join("smoke_track").path_join(file)), "missing " + file)


## Switches to the 3D preview through the map area: the ground and road are drawn from the stadium;
## then to the Elevation view, which draws the lap side-on.
func _preview_3d(main: Control) -> void:
	var area: VBoxContainer = main.map_area
	area.show_view(area.View.PREVIEW)
	_check(area.preview.visible and not main.view.visible, "3D preview not shown")
	_check(area.preview.tiles.size() > 0 and area.preview.road.mesh != null, "3D preview not drawn")
	area.show_view(area.View.ELEVATION)
	_check(area.elevation.visible and not main.view.visible, "Elevation view not shown")
	_check(area.elevation._data["section"].size() > 1, "Elevation view not drawn")
	area.show_view(area.View.MAP)
	_check(main.view.visible, "map not shown again")
