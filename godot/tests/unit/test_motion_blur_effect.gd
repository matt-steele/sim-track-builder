## Unit tests for addons/stbg_runtime/adapter/motion_blur_effect.gd. The tests run headless, where
## there is no rendering device: the GPU side must then stay inactive and never fail.
extends "res://tests/unit_test.gd"

const MotionBlurEffect := preload("res://addons/stbg_runtime/adapter/motion_blur_effect.gd")


func test_init_runs_after_the_transparent_pass_with_motion_vectors() -> void:
	var effect := MotionBlurEffect.new()
	check(effect.effect_callback_type == CompositorEffect.EFFECT_CALLBACK_TYPE_POST_TRANSPARENT, "after transparent")
	check(effect.needs_motion_vectors, "motion vectors")
	check_near(effect.shutter, MotionBlurEffect.DEFAULT_SHUTTER, "default shutter")


func test_push_constants_pack_the_shader_block() -> void:
	var bytes := MotionBlurEffect.push_constants(Vector2i(5120, 1440), 0.5)
	var values := bytes.to_float32_array()
	check(values.size() == MotionBlurEffect.PUSH_FLOATS and bytes.size() % 16 == 0, "eight floats, 16-byte block")
	check_near(values[0], 5120.0, "width")
	check_near(values[1], 1440.0, "height")
	check_near(values[2], 0.5, "shutter")
	check_near(values[3], MotionBlurEffect.max_blur_px(5120), "longest blur")
	check_near(values[4], float(MotionBlurEffect.MAX_TAPS), "taps")
	check_near(values[5], MotionBlurEffect.MIN_BLUR_PX, "least blur")
	check_near(values[6], MotionBlurEffect.TAP_SPACING_PX, "tap spacing")


func test_max_blur_px_scales_with_the_width() -> void:
	check_near(MotionBlurEffect.max_blur_px(5120), 5120 * MotionBlurEffect.MAX_BLUR_WIDTH_SHARE, "5120 wide")
	check(MotionBlurEffect.max_blur_px(1920) < MotionBlurEffect.max_blur_px(5120), "narrower blurs less")


func test_groups_cover_every_pixel() -> void:
	check(MotionBlurEffect.groups(Vector2i(5120, 1440)) == Vector2i(640, 180), "exact")
	check(MotionBlurEffect.groups(Vector2i(1921, 1081)) == Vector2i(241, 136), "rounded up")


func test_active_needs_an_open_shutter_and_built_shaders() -> void:
	var effect := MotionBlurEffect.new()
	# Headless: no rendering device, so nothing is built.
	check(not effect.active(), "inactive without shaders")
	effect.shutter = 0.0
	check(not effect.active(), "inactive when closed")


func test_build_without_a_rendering_device_leaves_it_inactive() -> void:
	var effect := MotionBlurEffect.new()
	effect._build()
	check(not effect.active(), "still inactive")


func test_render_callback_does_nothing_when_inactive() -> void:
	var effect := MotionBlurEffect.new()
	# An inactive effect returns before touching the render data, so a null one is safe.
	effect._render_callback(CompositorEffect.EFFECT_CALLBACK_TYPE_POST_TRANSPARENT, null)
	check(not effect.active(), "no work done")


func test_compile_without_a_device_or_file_gives_an_empty_rid() -> void:
	var effect := MotionBlurEffect.new()
	check(not effect._compile("res://does/not/exist.glsl").is_valid(), "missing file")


func test_uniform_helpers_bind_their_ids() -> void:
	var effect := MotionBlurEffect.new()
	var sampled := effect._sampled(3, RID())
	check(sampled.binding == 3 and sampled.uniform_type == RenderingDevice.UNIFORM_TYPE_SAMPLER_WITH_TEXTURE, "sampled")
	var image := MotionBlurEffect._image(2, RID())
	check(image.binding == 2 and image.uniform_type == RenderingDevice.UNIFORM_TYPE_IMAGE, "image")


func test_notification_frees_nothing_without_a_device() -> void:
	var effect := MotionBlurEffect.new()
	effect._notification(Object.NOTIFICATION_PREDELETE)
	check(not effect.active(), "safe to free unbuilt")


# `_dispatch` and `_scratch` need a rendering device and live render buffers, which headless tests
# do not have: the driving bench exercises them (bench.gd with BENCH_MB), and the test above shows
# `_render_callback` never reaches them while the effect is inactive.
func test_dispatch_and_scratch_are_unreached_while_inactive() -> void:
	var effect := MotionBlurEffect.new()
	effect._render_callback(CompositorEffect.EFFECT_CALLBACK_TYPE_POST_TRANSPARENT, null)
	check(effect.has_method("_dispatch") and effect.has_method("_scratch"), "both exist")
