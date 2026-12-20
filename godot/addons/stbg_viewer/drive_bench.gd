## The driver's-camera benchmark (STBG-23): loads a package the way the viewer does, applies the
## viewer's render settings, warms up, saves the fixed bookmark pictures, then drives the racing
## line at a steady speed with vsync off and writes `bench.json` (average and 1% low fps, GPU frame
## times, draw calls). Run windowed, never headless (scripts/windows/bench-viewer.ps1 does it):
##   godot --path viewer --resolution 5120x1440 --script res://addons/stbg_viewer/drive_bench.gd -- <package.stbg> <out dir> [seconds]
extends SceneTree

const Runtime := preload("res://addons/stbg_runtime/stbg_runtime.gd")
const RenderQuality := preload("res://addons/stbg_runtime/adapter/render_quality.gd")
const DrivePath := preload("res://addons/stbg_viewer/drive_path.gd")
const ViewerApp := preload("res://addons/stbg_viewer/viewer_app.gd")
const ViewerCamera := preload("res://addons/stbg_viewer/viewer_camera.gd")

## Driving speed, metres per second (180 km/h).
const SPEED_MPS := 50.0
## Default drive length, seconds, and the frames each bookmark settles before its picture.
const DEFAULT_SECONDS := 60.0
const BOOKMARK_SETTLE_FRAMES := 90
## Result file name and the share of frames reported as the GPU's slow tail.
const RESULT_FILE := "bench.json"
const GPU_TAIL := 0.99
## Exit codes.
const EXIT_OK := 0
const EXIT_LOAD_FAILED := 2

var _camera: ViewerCamera


func _init() -> void:
	process_frame.connect(_run, CONNECT_ONE_SHOT)


## The run's settings from the command line's user arguments: package, output folder, seconds.
static func parse_args(args: PackedStringArray) -> Dictionary:
	return {
		"package": args[0] if args.size() > 0 else "",
		"out": args[1] if args.size() > 1 else "",
		"seconds": float(args[2]) if args.size() > 2 else DEFAULT_SECONDS,
	}


func _run() -> void:
	var settings := parse_args(OS.get_cmdline_user_args())
	DirAccess.make_dir_recursive_absolute(settings["out"])
	var result := Runtime.load_track(settings["package"])
	if result["root"] == null:
		printerr("load failed: ", result["errors"])
		quit(EXIT_LOAD_FAILED)
		return
	# The same scene, light and render settings the viewer gives a package.
	var track: Node3D = result["root"]
	root.add_child(track)
	ViewerApp.turn_off_sdfgi(track)
	RenderQuality.apply(root.get_viewport())
	DisplayServer.window_set_vsync_mode(DisplayServer.VSYNC_DISABLED)
	RenderingServer.viewport_set_measure_render_time(root.get_viewport_rid(), true)
	_camera = ViewerCamera.new()
	_camera.current = true
	root.add_child(_camera)
	var samples: Array = result["manifest"].get("racing_line", {}).get("samples", [])
	await _camera.warm_up(ViewerApp.bounds_of(track))
	await _shoot_bookmarks(samples, settings["out"])
	var figures := await _drive(samples, settings["seconds"])
	write_result(settings["out"].path_join(RESULT_FILE), figures)
	print(JSON.stringify(figures))
	quit(EXIT_OK)


## Saves one picture per fixed bookmark into `out`.
func _shoot_bookmarks(samples: Array, out: String) -> void:
	for mark in DrivePath.bookmarks(samples):
		_camera.global_position = mark["eye"]
		_camera.look_at(mark["target"], Vector3.UP)
		for _frame in BOOKMARK_SETTLE_FRAMES:
			await process_frame
		root.get_viewport().get_texture().get_image().save_png(out.path_join(mark["name"] + ".png"))


## Drives the line for `seconds` and returns the frame figures.
func _drive(samples: Array, seconds: float) -> Dictionary:
	var line := DrivePath.points(samples)
	var cumulative := DrivePath.distances(line)
	var frames := PackedFloat32Array()
	var gpu_ms := PackedFloat32Array()
	var start := Time.get_ticks_usec()
	var last := start
	var metres := 0.0
	while line.size() >= 2 and (Time.get_ticks_usec() - start) < seconds * DrivePath.US_PER_S:
		var pose := DrivePath.drive_pose(line, cumulative, metres)
		_camera.global_position = pose["eye"]
		_camera.look_at(pose["target"], Vector3.UP)
		await process_frame
		# Step by the real frame time so the camera moves at a steady speed whatever the rate.
		var now := Time.get_ticks_usec()
		var dt := (now - last) / DrivePath.US_PER_S
		last = now
		frames.append(dt)
		gpu_ms.append(RenderingServer.viewport_get_measured_render_time_gpu(root.get_viewport_rid()))
		metres += SPEED_MPS * dt
	var figures := DrivePath.frame_stats(frames)
	figures["gpu_ms_p50"] = DrivePath.percentile(gpu_ms, 0.5)
	figures["gpu_ms_p99"] = DrivePath.percentile(gpu_ms, GPU_TAIL)
	figures["metres"] = metres
	figures["draw_calls"] = RenderingServer.get_rendering_info(RenderingServer.RENDERING_INFO_TOTAL_DRAW_CALLS_IN_FRAME)
	return figures


## Writes `figures` as indented JSON to `path`; returns false when the file cannot be opened.
static func write_result(path: String, figures: Dictionary) -> bool:
	var file := FileAccess.open(path, FileAccess.WRITE)
	if file == null:
		return false
	file.store_string(JSON.stringify(figures, "  "))
	file.close()
	return true
