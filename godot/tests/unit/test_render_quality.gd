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
