## Headless smoke test: loads the extension and the main scene, edits the oval,
## exports, and checks the files. Run with:
##   godot --headless --path godot --script res://tests/smoke.gd -- <output folder>
extends SceneTree

## Files the export must produce, relative to the track folder.
const EXPECTED := ["smoke_track.kn5", "models.ini", "map.png", "ai/fast_lane.ai", "ui/ui_track.json"]


func _init() -> void:
	var failures: Array[String] = []
	var args := OS.get_cmdline_user_args()
	if args.size() != 1:
		printerr("usage: godot --headless --path godot --script res://tests/smoke.gd -- <output folder>")
		quit(2)
		return
	var out_dir := args[0]
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	# The default oval has a lap and a preview.
	if main.session.lap_length() < 1000.0:
		failures.append("default lap too short")
	if main.session.outline(1).size() < 16:
		failures.append("preview outline missing")
	# A bad setting is reported and not applied.
	var lap_before: float = main.session.lap_length()
	if main.session.set_oval(500.0, -1.0, 14.0, true) == "":
		failures.append("bad radius accepted")
	if main.session.lap_length() != lap_before:
		failures.append("bad settings changed the track")
	# Export through the real UI path.
	main.out_dir.text = out_dir
	main.track_id.text = "smoke_track"
	if not main.export_track():
		failures.append("export failed: " + main.status.text)
	for file: String in EXPECTED:
		if not FileAccess.file_exists(out_dir.path_join("smoke_track").path_join(file)):
			failures.append("missing " + file)
	for failure in failures:
		printerr("SMOKE FAIL: ", failure)
	print("SMOKE ", "FAILED" if failures.size() > 0 else "OK")
	quit(1 if failures.size() > 0 else 0)
