## Checks the window and rendering settings in project.godot: the UI must not
## scale when the window grows (so the map gets the extra room), the window must
## be resizable, and 2D MSAA stays off: the Compatibility (GLES3) renderer does
## not support it and warns on every start (edges are antialiased in the painter).
extends "res://tests/unit_test.gd"

## Content scaling mode that keeps the UI at its natural size.
const STRETCH_DISABLED := "disabled"
## msaa_2d value for off.
const MSAA_OFF := 0


func test_ui_does_not_stretch_with_the_window() -> void:
	check(ProjectSettings.get_setting("display/window/stretch/mode") == STRETCH_DISABLED, "stretch mode")


func test_window_is_resizable_with_a_minimum() -> void:
	check(ProjectSettings.get_setting("display/window/size/resizable"), "not resizable")
	check(int(ProjectSettings.get_setting("display/window/size/min_width")) > 0, "min width")
	check(int(ProjectSettings.get_setting("display/window/size/min_height")) > 0, "min height")


## The app uses the Compatibility renderer, where 2D MSAA only produces a warning.
const COMPATIBILITY_RENDERER := "gl_compatibility"


func test_2d_msaa_is_off_on_the_compatibility_renderer() -> void:
	check(ProjectSettings.get_setting("rendering/renderer/rendering_method") == COMPATIBILITY_RENDERER, "renderer")
	check(int(ProjectSettings.get_setting("rendering/anti_aliasing/quality/msaa_2d")) == MSAA_OFF, "msaa on")


## The branded boot splash replaces the default Godot logo on launch.
func test_boot_splash_is_branded_and_shown() -> void:
	check(ProjectSettings.get_setting("application/boot_splash/show_image"), "splash hidden")
	var path := str(ProjectSettings.get_setting("application/boot_splash/image"))
	check(path != "", "splash image unset")
	check(FileAccess.file_exists(path), "splash image missing: %s" % path)
