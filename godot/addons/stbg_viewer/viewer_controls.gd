## Joins the viewer's control panel to the camera and the package: time of day moves the sun,
## the camera box switches between free flight and the driver's-eye ride along the racing
## line, and the playback bar plays, pauses, changes speed and scrubs that ride.
extends Node

const ViewerPanel := preload("res://addons/stbg_viewer/viewer_panel.gd")
const ViewerPlayback := preload("res://addons/stbg_viewer/viewer_playback.gd")
const DrivePath := preload("res://addons/stbg_viewer/drive_path.gd")
const LightingFeature := preload("res://addons/stbg_runtime/features/lighting_feature.gd")

## Hour shown when a package carries no lighting rig to read one from.
const DEFAULT_HOUR := 12.0

var panel: ViewerPanel
var playback := ViewerPlayback.new()
var _camera: Camera3D
## The package's lighting rig, or null.
var _rig: Node3D = null
var _line := PackedVector3Array()
var _cumulative := PackedFloat32Array()
var _mode := ViewerPanel.MODE_FREE


## Builds the panel under `layer` and wires it to `camera` (a ViewerCamera).
func setup(camera: Camera3D, layer: CanvasLayer) -> void:
	_camera = camera
	panel = ViewerPanel.new()
	layer.add_child(panel)
	panel.hour_changed.connect(set_hour)
	panel.mode_changed.connect(set_mode)
	panel.play_toggled.connect(toggle_play)
	panel.speed_changed.connect(playback.set_speed_index)
	panel.scrubbed.connect(scrub)
	panel.show_hour(DEFAULT_HOUR)
	panel.set_driver_available(false)


## Takes a freshly loaded package: its racing line (from `manifest`) and lighting rig under `root`.
func set_package(manifest: Dictionary, root: Node) -> void:
	var samples: Array = manifest.get("racing_line", {}).get("samples", [])
	_line = DrivePath.points(samples)
	_cumulative = DrivePath.distances(_line)
	playback.reset(_cumulative[_cumulative.size() - 1] if _cumulative.size() > 1 else 0.0)
	_rig = root.get_node_or_null(LightingFeature.RIG_NAME) as Node3D
	panel.set_driver_available(playback.has_line())
	panel.show_hour(LightingFeature.hour_of(_rig) if _rig != null else DEFAULT_HOUR)
	# A new package starts in free flight at its own start view.
	set_mode(ViewerPanel.MODE_FREE)
	panel.show_mode(ViewerPanel.MODE_FREE)
	panel.show_playing(false)
	_show_progress()


## Moves the sun to `hour` (hours from midnight), when the package has a lighting rig.
func set_hour(hour: float) -> void:
	if _rig != null:
		LightingFeature.set_time_of_day(_rig, hour)


## Switches the camera: `MODE_DRIVER` rides the line (when there is one), else free flight.
func set_mode(mode: int) -> void:
	_mode = mode if mode != ViewerPanel.MODE_DRIVER or playback.has_line() else ViewerPanel.MODE_FREE
	var driving := _mode == ViewerPanel.MODE_DRIVER
	_camera.free_look = not driving
	panel.set_playback_visible(driving)
	if not driving:
		playback.playing = false
		panel.show_playing(false)
	else:
		_apply_pose()


## True while the driver's-eye camera is selected.
func is_driving() -> bool:
	return _mode == ViewerPanel.MODE_DRIVER


## Plays or pauses the ride.
func toggle_play() -> void:
	panel.show_playing(playback.toggle())


## Jumps the ride to `share` (0 to 1) of the line.
func scrub(share: float) -> void:
	playback.seek(share)
	_apply_pose()
	_show_progress()


func _process(delta: float) -> void:
	# Ride the line only while playing; a paused or scrubbed camera is placed by `scrub`.
	if is_driving() and playback.playing:
		playback.advance(delta)
		_apply_pose()
		_show_progress()


## Puts the camera on the line at the current distance, looking ahead.
func _apply_pose() -> void:
	if not playback.has_line():
		return
	var pose := DrivePath.drive_pose(_line, _cumulative, playback.distance_m)
	_camera.aim(pose["eye"], pose["target"])


func _show_progress() -> void:
	panel.show_progress(playback.fraction(), playback.describe())
