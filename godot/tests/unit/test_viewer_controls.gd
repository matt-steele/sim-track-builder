## Unit tests for addons/stbg_viewer/viewer_controls.gd.
extends "res://tests/unit_test.gd"

const ViewerControls := preload("res://addons/stbg_viewer/viewer_controls.gd")
const ViewerCamera := preload("res://addons/stbg_viewer/viewer_camera.gd")
const ViewerPanel := preload("res://addons/stbg_viewer/viewer_panel.gd")
const LightingFeature := preload("res://addons/stbg_runtime/features/lighting_feature.gd")

## A straight 100 m line along -Z, two samples.
const MANIFEST := {"racing_line": {"samples": [{"position": [0, 0, 0]}, {"position": [0, 0, -100]}]}}


func _controls() -> ViewerControls:
	var camera: ViewerCamera = add(ViewerCamera.new())
	var layer: CanvasLayer = add(CanvasLayer.new())
	var controls: ViewerControls = add(ViewerControls.new())
	controls.setup(camera, layer)
	return controls


func test_setup_builds_a_panel_with_the_driver_choice_disabled() -> void:
	var controls := _controls()
	check(controls.panel.mode_box.is_item_disabled(ViewerPanel.MODE_DRIVER), "no line yet")


func test_set_package_reads_the_line_and_enables_the_driver_choice() -> void:
	var controls := _controls()
	var root := Node3D.new()
	controls.set_package(MANIFEST, root)
	check_near(controls.playback.length_m, 100.0, "length")
	check(not controls.panel.mode_box.is_item_disabled(ViewerPanel.MODE_DRIVER), "enabled")
	check(not controls.is_driving(), "starts free")
	root.free()


func test_set_package_without_a_line_has_no_ride() -> void:
	var controls := _controls()
	var root := Node3D.new()
	controls.set_package({}, root)
	controls.set_mode(ViewerPanel.MODE_DRIVER)
	check(not controls.is_driving(), "stays free without a line")
	root.free()


func test_driver_mode_places_the_camera_and_locks_free_look() -> void:
	var controls := _controls()
	var root := Node3D.new()
	controls.set_package(MANIFEST, root)
	controls.set_mode(ViewerPanel.MODE_DRIVER)
	var camera: ViewerCamera = controls._camera
	check(controls.is_driving() and not camera.free_look, "driving")
	check_near(camera.position.y, 1.2, "eye height")
	controls.set_mode(ViewerPanel.MODE_FREE)
	check(camera.free_look and not controls.playback.playing, "free again")
	root.free()


func test_play_advances_the_camera_and_scrub_jumps() -> void:
	var controls := _controls()
	var root := Node3D.new()
	controls.set_package(MANIFEST, root)
	controls.set_mode(ViewerPanel.MODE_DRIVER)
	controls.toggle_play()
	controls._process(1.0)
	check_near(controls.playback.distance_m, 40.0, "one second at base speed")
	controls.scrub(0.25)
	check_near(controls._camera.position.z, -25.0, "scrubbed")
	check(controls.panel.progress_text.text == "25 / 100 m", controls.panel.progress_text.text)
	root.free()


func test_set_hour_moves_the_rig_and_set_package_reads_it_back() -> void:
	var controls := _controls()
	var root := Node3D.new()
	var rig := Node3D.new()
	rig.name = LightingFeature.RIG_NAME
	rig.set_meta(LightingFeature.META_LATITUDE, 40.0)
	var sun := DirectionalLight3D.new()
	sun.name = "Sun"
	rig.add_child(sun)
	root.add_child(rig)
	rig.set_meta(LightingFeature.META_HOUR, 9.0)
	controls.set_package(MANIFEST, root)
	check_near(controls.panel.time_slider.value, 9.0, "slider shows the rig's hour")
	controls.set_hour(15.0)
	check_near(LightingFeature.hour_of(rig), 15.0, "rig moved")
	root.free()
