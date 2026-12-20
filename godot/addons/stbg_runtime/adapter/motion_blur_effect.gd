## Motion blur as a compositor effect: after the transparent pass (before tone mapping, so bright
## highlights streak as a camera shutter would show them) each pixel is averaged along its own
## motion from the renderer's velocity buffer. Camera motion and moving objects blur in one pass;
## what moves with the camera stays sharp. Set `shutter` to 0 to switch it off without a rebuild.
## Adapter layer: engine calls only.
extends CompositorEffect

## The compute shaders, imported by Godot as RDShaderFiles: the blur into a scratch image, and the
## pass that copies the blurred (moving) pixels back over the colour.
const SHADER_PATH := "res://addons/stbg_runtime/adapter/motion_blur.glsl"
const RESOLVE_SHADER_PATH := "res://addons/stbg_runtime/adapter/motion_blur_resolve.glsl"
## Share of the frame the shutter is open: 0.5 is a film camera's 180 degree shutter.
const DEFAULT_SHUTTER := 0.5
## Longest blur as a share of the render width (about 26 px at 5120 wide), so a flick of the view
## never smears the whole screen and the tap count stays bounded.
const MAX_BLUR_WIDTH_SHARE := 0.005
## Most colour reads per pixel along the blur, and the motion in pixels each one covers: the
## per-pixel jitter fills the gaps, so taps closer than a few pixels only cost time.
const MAX_TAPS := 6
const TAP_SPACING_PX := 3.0
## Motion shorter than this many pixels is left sharp, at the cost of one read.
const MIN_BLUR_PX := 0.5
## The shader's work group side, pixels (its local_size_x and local_size_y).
const GROUP_SIDE := 8
## Floats in the shader's push constant block (padded to 16 bytes).
const PUSH_FLOATS := 8
## Scratch texture holding the blurred pixels: context and name in the render buffers.
const SCRATCH_CONTEXT := &"stbg_motion_blur"
const SCRATCH_NAME := &"blurred"

## Share of the frame the shutter is open; 0 disables the effect.
var shutter := DEFAULT_SHUTTER

var _rd: RenderingDevice
var _shader := RID()
var _pipeline := RID()
var _resolve_shader := RID()
var _resolve_pipeline := RID()
var _sampler := RID()


func _init() -> void:
	# Run after the transparent pass and ask for motion vectors even with no TAA.
	effect_callback_type = EFFECT_CALLBACK_TYPE_POST_TRANSPARENT
	needs_motion_vectors = true
	RenderingServer.call_on_render_thread(_build)


func _notification(what: int) -> void:
	# Free the GPU objects with the effect, so a closed track leaks nothing.
	if what == NOTIFICATION_PREDELETE and _rd != null:
		for rid: RID in [_pipeline, _shader, _resolve_pipeline, _resolve_shader, _sampler]:
			if rid.is_valid():
				_rd.free_rid(rid)


## The shader's push constants for a render of `size` pixels at `open_share` shutter.
static func push_constants(size: Vector2i, open_share: float) -> PackedByteArray:
	var values := PackedFloat32Array([size.x, size.y, open_share, max_blur_px(size.x), MAX_TAPS, MIN_BLUR_PX, TAP_SPACING_PX])
	values.resize(PUSH_FLOATS)
	return values.to_byte_array()


## Longest blur in pixels for a render `width` pixels wide.
static func max_blur_px(width: int) -> float:
	return width * MAX_BLUR_WIDTH_SHARE


## Work groups that cover a render of `size` pixels.
static func groups(size: Vector2i) -> Vector2i:
	return Vector2i(ceili(float(size.x) / GROUP_SIDE), ceili(float(size.y) / GROUP_SIDE))


## True when the effect has work to do: a shutter is open and the shader built.
func active() -> bool:
	return shutter > 0.0 and _pipeline.is_valid() and _resolve_pipeline.is_valid()


## Builds the shaders, pipelines and sampler on the render thread. Without a rendering device
## (headless, Compatibility renderer) nothing is built and the effect stays inactive.
func _build() -> void:
	_rd = RenderingServer.get_rendering_device()
	if _rd == null:
		return
	_shader = _compile(SHADER_PATH)
	_resolve_shader = _compile(RESOLVE_SHADER_PATH)
	if not (_shader.is_valid() and _resolve_shader.is_valid()):
		return
	_pipeline = _rd.compute_pipeline_create(_shader)
	_resolve_pipeline = _rd.compute_pipeline_create(_resolve_shader)
	var state := RDSamplerState.new()
	state.min_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	state.mag_filter = RenderingDevice.SAMPLER_FILTER_LINEAR
	_sampler = _rd.sampler_create(state)


func _render_callback(_type: int, render_data: RenderData) -> void:
	# Blur each view into the scratch image, then copy the moving pixels back over its colour.
	if not active():
		return
	var buffers := render_data.get_render_scene_buffers() as RenderSceneBuffersRD
	if buffers == null:
		return
	var size := buffers.get_internal_size()
	if size.x == 0 or size.y == 0:
		return
	var scratch := _scratch(buffers, size)
	var constants := push_constants(size, shutter)
	var count := groups(size)
	for view in buffers.get_view_count():
		var colour := buffers.get_color_layer(view)
		var velocity := buffers.get_velocity_layer(view)
		var blur_set := UniformSetCacheRD.get_cache(_shader, 0, [_sampled(0, colour), _sampled(1, velocity), _image(2, scratch)])
		var resolve_set := UniformSetCacheRD.get_cache(_resolve_shader, 0, [_sampled(0, velocity), _image(1, scratch), _image(2, colour)])
		# The blur, a barrier so every scratch pixel is written, then the copy back.
		var list := _rd.compute_list_begin()
		_dispatch(list, _pipeline, blur_set, constants, count)
		_rd.compute_list_add_barrier(list)
		_dispatch(list, _resolve_pipeline, resolve_set, constants, count)
		_rd.compute_list_end()


## Runs `pipeline` with `uniforms` and the push `constants` over `count` work groups in `list`.
func _dispatch(list: int, pipeline: RID, uniforms: RID, constants: PackedByteArray, count: Vector2i) -> void:
	_rd.compute_list_bind_compute_pipeline(list, pipeline)
	_rd.compute_list_bind_uniform_set(list, uniforms, 0)
	_rd.compute_list_set_push_constant(list, constants, constants.size())
	_rd.compute_list_dispatch(list, count.x, count.y, 1)


## The scratch texture for the blurred pixels, made (or remade at a new size) by the buffers.
func _scratch(buffers: RenderSceneBuffersRD, size: Vector2i) -> RID:
	var usage := RenderingDevice.TEXTURE_USAGE_SAMPLING_BIT | RenderingDevice.TEXTURE_USAGE_STORAGE_BIT
	if not buffers.has_texture(SCRATCH_CONTEXT, SCRATCH_NAME):
		buffers.create_texture(SCRATCH_CONTEXT, SCRATCH_NAME, RenderingDevice.DATA_FORMAT_R16G16B16A16_SFLOAT, usage, RenderingDevice.TEXTURE_SAMPLES_1, size, 1, 1, true, false)
	return buffers.get_texture(SCRATCH_CONTEXT, SCRATCH_NAME)


## A shader built from the RDShaderFile at `path`, or an empty RID when it cannot load.
func _compile(path: String) -> RID:
	# Check first: load() prints an engine error for a missing file, which fails the test job.
	if not ResourceLoader.exists(path):
		return RID()
	var file := load(path) as RDShaderFile
	if file == null:
		return RID()
	return _rd.shader_create_from_spirv(file.get_spirv())


## A uniform that samples `texture` through the linear sampler at `binding`.
func _sampled(binding: int, texture: RID) -> RDUniform:
	var uniform := RDUniform.new()
	uniform.uniform_type = RenderingDevice.UNIFORM_TYPE_SAMPLER_WITH_TEXTURE
	uniform.binding = binding
	uniform.add_id(_sampler)
	uniform.add_id(texture)
	return uniform


## A storage image uniform for `texture` at `binding`.
static func _image(binding: int, texture: RID) -> RDUniform:
	var uniform := RDUniform.new()
	uniform.uniform_type = RenderingDevice.UNIFORM_TYPE_IMAGE
	uniform.binding = binding
	uniform.add_id(texture)
	return uniform
