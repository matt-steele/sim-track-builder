## Headless edit timing (T-161): opens a track in the real editor window and prints how
## long a selection and an edit take to show, on the map and in the 3D preview. Run with:
##   godot --headless --path godot --script res://tests/perf/edit_timing.gd -- <track.stbtrack> [--crowd]
## `--crowd` first adds default kerbs and drivable areas, to make a plain circuit busy.
## scripts/time-edit.sh runs this and holds the result against a budget.
extends SceneTree

const AppState := preload("res://ui/app_state.gd")
const EditTimer := preload("res://tests/perf/edit_timer.gd")

## The flag that adds default kerbs and areas before timing.
const CROWD_FLAG := "--crowd"
## Exit codes: wrong arguments, and a track that would not open or fill.
const EXIT_USAGE := 2
const EXIT_TRACK := 1


func _init() -> void:
	# Never read or write the real user's saved state during a timing run.
	AppState.enabled = false
	# Run after the first frame so the scene is fully ready; quit on every path.
	process_frame.connect(_run, CONNECT_ONE_SHOT)


func _run() -> void:
	var args := OS.get_cmdline_user_args()
	if args.is_empty():
		printerr("usage: godot --headless --path godot --script res://tests/perf/edit_timing.gd -- <track.stbtrack> [--crowd]")
		quit(EXIT_USAGE)
		return
	var main: Control = load("res://main.tscn").instantiate()
	root.add_child(main)
	# Open the track, and fill it with kerbs and areas if asked.
	var error: String = main.session.open_file(args[0])
	if error == "" and args.has(CROWD_FLAG):
		error = EditTimer.crowd(main.session)
	if error != "":
		printerr("edit timing: ", error)
		quit(EXIT_TRACK)
		return
	main.refresh()
	print(EditTimer.report(EditTimer.measure(main)))
	quit(0)
