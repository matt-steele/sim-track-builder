## Unit tests for addons/stbg_viewer/viewer_input.gd.
extends "res://tests/unit_test.gd"

const ViewerInput := preload("res://addons/stbg_viewer/viewer_input.gd")


func test_register_adds_every_action_once() -> void:
	ViewerInput.register()
	for action: StringName in ViewerInput.KEYS:
		check(InputMap.has_action(action), "%s exists" % action)
	check(ViewerInput.register() == 0, "second call adds nothing")
