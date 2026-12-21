## Entry point of the visual checks. Needs a rendering driver, so run it under a display
## (xvfb in CI), never with `--headless`:
##   godot --path godot --rendering-driver opengl3 --script res://visual/visual_check.gd -- \
##     --base <dir> --out <dir> [--update] [--allow-changes] [--ui] [--track <export folder>]...
## Exits 0 when every picture matches the base commit's, 1 on any mismatch, 2 on bad arguments.
extends SceneTree

const AppState := preload("res://ui/app_state.gd")

const Config := preload("res://visual/visual_config.gd")
const Runner := preload("res://visual/visual_runner.gd")
const RubberShot := preload("res://visual/rubber_shot.gd")
const TrackRenderer := preload("res://visual/track_renderer.gd")
const UiShots := preload("res://visual/ui_shots.gd")


func _init() -> void:
	# Never read or write the real user's saved state during a test run.
	AppState.enabled = false
	# Start once the first frame is up so the renderer is ready.
	process_frame.connect(_run, CONNECT_ONE_SHOT)


func _run() -> void:
	var options := Runner.parse_args(OS.get_cmdline_user_args())
	if options["error"] != "":
		printerr(options["error"])
		quit(2)
		return
	var failures := 0
	for track_dir in options["tracks"]:
		failures += await _check_track(track_dir, options)
	if options["ui"]:
		var shots: Dictionary = await UiShots.take(self)
		for name in shots:
			failures += _report(Runner.check_picture(name, shots[name], options, Config.UI_MAX_BAD_FRACTION))
		failures += await _check_rubber(options)
	print("VISUAL ", "FAILED (%d)" % failures if failures > 0 else "OK")
	quit(1 if failures > 0 else 0)


## Renders and checks every view of one exported track; returns the number of failures.
func _check_track(track_dir: String, options: Dictionary) -> int:
	var scene := Kn5Scene.new()
	var error: String = scene.load(Runner.kn5_path(track_dir))
	if error != "":
		return _report({"ok": false, "message": "%s: %s" % [track_dir, error]})
	var failures := 0
	var pictures: Dictionary = await TrackRenderer.render_views(self, scene)
	for view in pictures:
		var name := "%s_%s" % [Runner.track_id(track_dir), view]
		failures += _report(Runner.check_picture(name, pictures[view], options, Config.TRACK_MAX_BAD_FRACTION))
	return failures


## Draws the road with and without rubber (STBG-27), checks both pictures and that the rubber
## shows; returns the number of failures. Skipped when the extension is not loaded.
func _check_rubber(options: Dictionary) -> int:
	var pictures: Dictionary = await RubberShot.take(self)
	if pictures.is_empty():
		return 0
	var failures := 0
	for name in pictures:
		failures += _report(Runner.check_picture(name, pictures[name], options, Config.TRACK_MAX_BAD_FRACTION))
	if not RubberShot.shows_rubber(pictures):
		return failures + _report({"ok": false, "message": "no rubber shows on the road"})
	return failures + _report({"ok": true, "message": "rubber shows on the road"})


## Prints one result line; returns 1 for a failure, else 0.
func _report(result: Dictionary) -> int:
	if result["ok"]:
		print("VISUAL ok: ", result["message"])
		return 0
	printerr("VISUAL FAIL: ", result["message"])
	return 1
