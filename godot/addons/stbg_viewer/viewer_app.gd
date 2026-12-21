## The .stbg viewer's main node (STBG-23): opens a package folder with the Formula Libre runtime
## add-on and lets the user fly around it. Runs on the runtime Godot (4.8), not the editor's.
extends Node3D

const Runtime := preload("res://addons/stbg_runtime/stbg_runtime.gd")
const ViewerCamera := preload("res://addons/stbg_viewer/viewer_camera.gd")
const ViewerInput := preload("res://addons/stbg_viewer/viewer_input.gd")
const ViewerControls := preload("res://addons/stbg_viewer/viewer_controls.gd")
const FrameMonitor := preload("res://addons/stbg_runtime/features/frame_monitor.gd")
const RenderQuality := preload("res://addons/stbg_runtime/adapter/render_quality.gd")

## Texts shown to the user.
const TITLE := "Sim Track Builder .stbg viewer"
const HELP := "Open a .stbg folder (button, or drop it on the window).  Hold right mouse to look, WASD to move, Q/E down/up, Shift fast, Ctrl slow, wheel changes speed."
const NO_PACKAGE_DROPPED := "Drop a folder whose name ends in .stbg"
const OPEN_LABEL := "Open .stbg folder..."
const DIALOG_TITLE := "Choose a .stbg package folder"
## Folder suffix of a package.
const PACKAGE_SUFFIX := ".stbg"
## Ambient light for a package whose manifest carries no lighting of its own.
const FALLBACK_AMBIENT := Color(0.75, 0.78, 0.85)
const FALLBACK_AMBIENT_ENERGY := 1.0
## Status lines are cut at this many errors so a broken package cannot fill the screen.
const MAX_ERRORS_SHOWN := 5
## Cover shown while the warm-up turn runs, so the first-use stalls (shader, mesh and instance
## uploads, 48 ms on the first frame at the grid) happen out of sight.
const LOADING_TEXT := "Loading..."
const LOADING_COLOUR := Color(0.05, 0.06, 0.08)
## Seconds between updates of the frame readout.
const READOUT_INTERVAL_S := 0.5

var _camera: ViewerCamera
var _status: Label
var _readout: Label
var _monitor: FrameMonitor
## Seconds since the readout was last written.
var _since_readout := 0.0
var _dialog: FileDialog
## Time of day, camera choice and playback.
var _controls: ViewerControls
## The loaded package's root, or null.
var _track: Node3D = null
## The loading cover over the scene while a package warms up.
var _loading: ColorRect


func _ready() -> void:
	# Build the scene in code: keys, camera, interface, then open a folder given on the command line.
	get_window().title = TITLE
	RenderQuality.apply(get_viewport())
	ViewerInput.register()
	_camera = ViewerCamera.new()
	_camera.current = true
	add_child(_camera)
	_build_ui()
	_monitor = FrameMonitor.new()
	add_child(_monitor)
	get_window().files_dropped.connect(_on_files_dropped)
	var args := OS.get_cmdline_user_args()
	if not args.is_empty():
		open_package(args[0])


## The package folder in `paths` (a dropped list), or "" when none ends in `.stbg`.
static func first_package(paths: PackedStringArray) -> String:
	for path in paths:
		if path.trim_suffix("/").trim_suffix("\\").ends_with(PACKAGE_SUFFIX):
			return path
	return ""


func _process(delta: float) -> void:
	# Refresh the frame readout twice a second, not every frame, so reading it is not itself a cost.
	_since_readout += delta
	if _since_readout >= READOUT_INTERVAL_S:
		_since_readout = 0.0
		_readout.text = _monitor.describe()


## One status line for a load `result` (from the add-on's `load_track`).
static func summarize(result: Dictionary) -> String:
	# Failure first: list a few errors, then say how many more there are.
	var errors: Array = result.get("errors", [])
	if not result.get("ok", false) and result.get("root") == null:
		return "Could not open: " + "; ".join(errors.slice(0, MAX_ERRORS_SHOWN))
	var stats: Dictionary = result.get("stats", {})
	var text := "Loaded. " + ", ".join(PackedStringArray(stats.keys().map(func(k): return "%s %s" % [k, stats[k]])))
	if not errors.is_empty():
		text += "  (%d problems: %s)" % [errors.size(), "; ".join(errors.slice(0, MAX_ERRORS_SHOWN))]
	return text


## The box around every visible mesh under `root` (an empty box when there are none).
static func bounds_of(root: Node) -> AABB:
	var box := AABB()
	var first := true
	for node in root.find_children("*", "VisualInstance3D", true, false):
		# Transform each mesh box into the root's space before merging.
		var visual := node as VisualInstance3D
		var local := visual.global_transform * visual.get_aabb()
		box = local if first else box.merge(local)
		first = false
	return box


## The start of the driving line as `{"position": Vector3, "forward": Vector3}`: the first
## racing-line sample, else the first spawn. Empty when the manifest has neither.
static func start_pose(manifest: Dictionary) -> Dictionary:
	# Prefer the racing line; fall back to the first spawn point.
	var samples: Array = manifest.get("racing_line", {}).get("samples", [])
	var spawns: Array = manifest.get("spawns", [])
	var first = samples[0] if not samples.is_empty() else (spawns[0] if not spawns.is_empty() else null)
	if first == null:
		return {}
	var at: Array = first.get("position", [])
	var ahead: Array = first.get("forward", [])
	# A short or missing vector means no usable start.
	if at.size() < 3 or ahead.size() < 3:
		return {}
	return {"position": Vector3(at[0], at[1], at[2]), "forward": Vector3(ahead[0], ahead[1], ahead[2])}


## Replaces the shown package with the one in `folder`; returns true when it loaded cleanly.
func open_package(folder: String) -> bool:
	# Drop the old package first so two never share the scene or its memory.
	if _track != null:
		_track.queue_free()
		_track = null
	var result := Runtime.load_track(folder)
	_status.text = summarize(result)
	_monitor.reset()
	_track = result["root"]
	if _track != null:
		add_child(_track)
		_add_fallback_light(_track)
		turn_off_sdfgi(_track)
		_controls.set_package(result["manifest"], _track)
		# Start at the driving line when the package has one, else frame the whole package.
		var start := start_pose(result["manifest"])
		if start.is_empty():
			_camera.frame(bounds_of(_track))
		else:
			_camera.place_at_driver(start["position"], start["forward"])
		# Look round once under the loading cover, so the first frames anyone sees are not the hitch.
		_warm_up_behind_cover()
	return result["ok"]


## Switches SDFGI off in every environment under `root`. The viewer lights from the sun and
## sky alone: SDFGI added a second, much brighter bounce over open terrain that whited out
## Cholla in Forward+ (STBG-23 feedback), and it is slow to build for a flying camera.
static func turn_off_sdfgi(root: Node) -> void:
	for node in root.find_children("*", "WorldEnvironment", true, false):
		var holder := node as WorldEnvironment
		if holder.environment != null:
			holder.environment.sdfgi_enabled = false


## Adds a plain environment when the package brought none, so it is never pitch black.
func _add_fallback_light(root: Node) -> void:
	if not root.find_children("*", "WorldEnvironment", true, false).is_empty():
		return
	var env := Environment.new()
	env.ambient_light_source = Environment.AMBIENT_SOURCE_COLOR
	env.ambient_light_color = FALLBACK_AMBIENT
	env.ambient_light_energy = FALLBACK_AMBIENT_ENERGY
	var holder := WorldEnvironment.new()
	holder.environment = env
	root.add_child(holder)


## Covers the scene, runs the camera warm-up turn, then uncovers it. Runs on its own (not awaited).
func _warm_up_behind_cover() -> void:
	_loading.visible = true
	await _camera.warm_up(bounds_of(_track) if _track != null else AABB())
	_loading.visible = false


## The button, help text, status line and folder dialog.
func _build_ui() -> void:
	var layer := CanvasLayer.new()
	add_child(layer)
	# The loading cover sits under the buttons and text (added first) and above the scene.
	_loading = ColorRect.new()
	_loading.color = LOADING_COLOUR
	_loading.set_anchors_preset(Control.PRESET_FULL_RECT)
	_loading.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_loading.visible = false
	var loading_text := Label.new()
	loading_text.text = LOADING_TEXT
	loading_text.set_anchors_preset(Control.PRESET_CENTER)
	_loading.add_child(loading_text)
	layer.add_child(_loading)
	_controls = ViewerControls.new()
	add_child(_controls)
	_controls.setup(_camera, layer)
	var box := VBoxContainer.new()
	layer.add_child(box)
	var open := Button.new()
	open.text = OPEN_LABEL
	open.pressed.connect(func() -> void: _dialog.popup_centered_ratio())
	box.add_child(open)
	# Help text, then the status line the loads report to.
	var help := Label.new()
	help.text = HELP
	box.add_child(help)
	_status = Label.new()
	box.add_child(_status)
	_readout = Label.new()
	box.add_child(_readout)
	_dialog = FileDialog.new()
	_dialog.file_mode = FileDialog.FILE_MODE_OPEN_DIR
	_dialog.access = FileDialog.ACCESS_FILESYSTEM
	_dialog.title = DIALOG_TITLE
	_dialog.dir_selected.connect(open_package)
	layer.add_child(_dialog)


func _on_files_dropped(paths: PackedStringArray) -> void:
	var folder := first_package(paths)
	# Say so when nothing dropped is a package, rather than doing nothing.
	if folder == "":
		_status.text = NO_PACKAGE_DROPPED
		return
	open_package(folder)
