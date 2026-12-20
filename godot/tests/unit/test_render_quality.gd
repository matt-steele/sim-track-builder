## Unit tests for addons/stbg_runtime/adapter/render_quality.gd.
extends "res://tests/unit_test.gd"

const RenderQuality := preload("res://addons/stbg_runtime/adapter/render_quality.gd")


func test_modes_list_taa_first() -> void:
	check(RenderQuality.modes()[0] == RenderQuality.AA_TAA, "taa first")
	check(RenderQuality.modes().size() == 3, "three modes")


func test_apply_sets_one_anti_aliasing_mode() -> void:
	var viewport := SubViewport.new()
	RenderQuality.apply(viewport)
	check(viewport.use_taa and viewport.msaa_3d == Viewport.MSAA_DISABLED, "taa by default")
	check(viewport.anisotropic_filtering_level == Viewport.ANISOTROPY_16X, "anisotropic")
	RenderQuality.apply(viewport, RenderQuality.AA_FSR2)
	check(not viewport.use_taa and viewport.scaling_3d_mode == Viewport.SCALING_3D_MODE_FSR2, "fsr2")
	check_near(viewport.scaling_3d_scale, RenderQuality.FSR2_SCALE, "fsr2 scale")
	RenderQuality.apply(viewport, "nonsense")
	check(viewport.use_taa and is_equal_approx(viewport.scaling_3d_scale, 1.0), "unknown falls back to taa")
	viewport.free()


func test_apply_motion_blur_gives_the_camera_one_effect_and_zero_removes_it() -> void:
	var camera := Camera3D.new()
	var effect := RenderQuality.apply_motion_blur(camera, 0.25)
	check(effect != null and camera.compositor != null, "effect attached")
	check(camera.compositor.compositor_effects.size() == 1, "one effect")
	check_near(effect.shutter, 0.25, "shutter passed on")
	check(effect.needs_motion_vectors, "asks for motion vectors")
	check(RenderQuality.apply_motion_blur(camera, 0.0) == null and camera.compositor == null, "zero removes it")
	camera.free()
