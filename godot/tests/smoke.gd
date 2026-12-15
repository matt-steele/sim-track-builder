## Headless smoke test: loads the extension and the main scene, builds a circuit
## through the editor's own controls, checks selection, undo, presets and save,
## then exports and checks the files. Run with:
##   godot --headless --path godot --script res://tests/smoke.gd -- <output folder>
extends SceneTree

## Files the export must produce, relative to the track folder.
const EXPECTED := ["smoke_track.kn5", "models.ini", "map.png", "ai/fast_lane.ai", "ui/ui_track.json"]
## Straight length for the test circuit: long enough for the grid and pits, metres.
const STRAIGHT_M := 250.0
## A bundled preset that must open.
const PRESET := "res://presets/03-medium-90.stbtrack"

var failures: Array[String] = []


func _check(ok: bool, what: String) -> void:
	if not ok:
		failures.append(what)


## Turns the editor's starting layout into a square: four long straights and four 90° corners.
func _build_square(main: Control) -> void:
	var editor: RefCounted = main.editor
	editor.set_field(1, "turn_deg", 90.0)
	main._select(2)
	for i in 3:
		main._add(main.KIND_CORNER)
		editor.set_field(editor.selected(), "turn_deg", 90.0)
		main._add(main.KIND_STRAIGHT)
	for i in [0, 2, 4, 6]:
		editor.set_field(i, "length", STRAIGHT_M)


func _init() -> void:
	var args := OS.get_cmdline_user_args()
	if args.size() != 1:
		printerr("usage: godot --headless --path godot --script res://tests/smoke.gd -- <output folder>")
		quit(2)
		return
	var out_dir := args[0]
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	var editor: RefCounted = main.editor
	# The starting layout draws, and a click on it selects an element.
	_check(editor.element_count() == 3, "starting layout")
	_check(editor.preview()["left"].size() > 16, "preview outline missing")
	main._on_ground_clicked(Vector2(1.0, 0.0))
	_check(editor.selected() == 0, "click did not select")
	_check(main.panel.get_child_count() > 2, "element panel empty")
	# A bad field is refused; an add can be undone.
	_check(editor.set_field(0, "turn_deg", 10.0) != "", "straight accepted degrees")
	main._add(main.KIND_CHICANE)
	main._undo()
	_check(editor.element_count() == 3, "undo did not remove the chicane")
	# Build a circuit, close it, save it, and export it.
	_build_square(main)
	_check(editor.status()["can_close"], "square cannot close: " + main.status.text)
	main._toggle_loop()
	_check(editor.status()["closed"], "loop did not close")
	_check(main.save_file(out_dir.path_join("square")), "save failed: " + main.status.text)
	main.out_dir.text = out_dir
	main.track_id.text = "smoke_track"
	_check(main.export_track(), "export failed: " + main.export_status.text)
	for file: String in EXPECTED:
		_check(FileAccess.file_exists(out_dir.path_join("smoke_track").path_join(file)), "missing " + file)
	# Presets and saved files open.
	_check(main.open_file(ProjectSettings.globalize_path(PRESET)), "preset failed: " + main.status.text)
	_check(editor.element_count() == 3, "preset not loaded")
	_check(main.open_file(out_dir.path_join("square.stbtrack")), "reopen failed: " + main.status.text)
	_check(editor.status()["closed"], "saved circuit did not reopen closed")
	for failure in failures:
		printerr("SMOKE FAIL: ", failure)
	print("SMOKE ", "FAILED" if failures.size() > 0 else "OK")
	quit(1 if failures.size() > 0 else 0)
