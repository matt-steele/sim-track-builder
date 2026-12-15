## Headless smoke test: loads the extension and the main scene, builds a closed
## circuit through the editor's own controls, exports it, and checks the files. Run with:
##   godot --headless --path godot --script res://tests/smoke.gd -- <output folder>
extends SceneTree

const AppState := preload("res://ui/app_state.gd")

## The centreline sample the profile slice goes on (on the first straight).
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
	main.view.profile_tapped.emit(main.session.edge(TrackSession.EDGE_CENTRE)[SLICE_SAMPLE])
	_check(panel.selected_slice != "", "profile slice not added: " + main.status.text)
	_check(main.profile_inspector.set_preset("crowned"), "crowned preset refused")
	_check(main.session.profile_slices()[0]["preset"] == "crowned", "slice not crowned")
	panel.set_editing(false)


func _export(main: Control, out_dir: String) -> void:
	var export_panel: VBoxContainer = main.export_panel
	export_panel.out_dir.text = out_dir
	export_panel.track_id.text = "smoke_track"
	_check(export_panel.export_track(), "export failed: " + main.status.text)
	for file: String in EXPECTED:
		_check(FileAccess.file_exists(out_dir.path_join("smoke_track").path_join(file)), "missing " + file)


## Switches to the 3D preview with its button: the ground and road are drawn from the stadium.
func _preview_3d(main: Control) -> void:
	var area: VBoxContainer = main.map_area
	area.preview_button.pressed.emit()
	_check(area.preview.visible and not main.view.visible, "3D preview not shown")
	_check(area.preview.tiles.size() > 0 and area.preview.road.mesh != null, "3D preview not drawn")
	area.map_button.pressed.emit()
	_check(main.view.visible, "map not shown again")
