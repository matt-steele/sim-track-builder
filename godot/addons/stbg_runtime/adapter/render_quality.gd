## Renderer settings a host applies to the viewport that draws a track, for a clean, stable image
## at high frame rates from the driver's seat: temporal anti-aliasing (it resolves leaf cards,
## grass blades and specular sparkle that MSAA cannot reach, at a third of 4x MSAA's cost at
## 5120x1440), 16x anisotropic filtering for the road at grazing angles, and a sharp shadow map.
## Adapter layer: engine calls only.
extends RefCounted

const MotionBlurEffect := preload("res://addons/stbg_runtime/adapter/motion_blur_effect.gd")

## Anti-aliasing modes by name.
const AA_TAA := "taa"
const AA_FSR2 := "fsr2"
const AA_NONE := "none"
const DEFAULT_AA := AA_TAA
## FSR 2 internal resolution scale when that mode is picked (0.77 is AMD's "quality").
const FSR2_SCALE := 0.77
const FSR2_SHARPNESS := 0.3
## Directional shadow map size, texels a side, and soft-shadow filter quality.
const SHADOW_ATLAS_SIZE := 4096
const SHADOW_ATLAS_16_BITS := true
const SOFT_SHADOW_QUALITY := RenderingServer.SHADOW_QUALITY_SOFT_LOW


## Gives `camera` motion blur with the shutter open for `shutter` of each frame (0 removes it).
## The blur reads the velocity buffer TAA and FSR 2 already draw, so with either it costs only its
## own pass. Returns the effect so a host can change its shutter later.
static func apply_motion_blur(camera: Camera3D, shutter: float = MotionBlurEffect.DEFAULT_SHUTTER) -> CompositorEffect:
	if shutter <= 0.0:
		camera.compositor = null
		return null
	var effect := MotionBlurEffect.new()
	effect.shutter = shutter
	var compositor := Compositor.new()
	compositor.compositor_effects = [effect]
	camera.compositor = compositor
	return effect


## The modes a host may pick from.
static func modes() -> Array[String]:
	return [AA_TAA, AA_FSR2, AA_NONE]


## Applies the settings to `viewport` with anti-aliasing `mode` (an unknown name gets TAA), and
## the renderer-wide shadow settings.
static func apply(viewport: Viewport, mode: String = DEFAULT_AA) -> void:
	var picked := mode if mode in modes() else DEFAULT_AA
	# Start from no anti-aliasing so switching modes never stacks two.
	viewport.msaa_3d = Viewport.MSAA_DISABLED
	viewport.screen_space_aa = Viewport.SCREEN_SPACE_AA_DISABLED
	viewport.use_taa = picked == AA_TAA
	viewport.scaling_3d_mode = Viewport.SCALING_3D_MODE_FSR2 if picked == AA_FSR2 else Viewport.SCALING_3D_MODE_BILINEAR
	viewport.scaling_3d_scale = FSR2_SCALE if picked == AA_FSR2 else 1.0
	viewport.fsr_sharpness = FSR2_SHARPNESS
	viewport.anisotropic_filtering_level = Viewport.ANISOTROPY_16X
	RenderingServer.directional_shadow_atlas_set_size(SHADOW_ATLAS_SIZE, SHADOW_ATLAS_16_BITS)
	RenderingServer.directional_soft_shadow_filter_set_quality(SOFT_SHADOW_QUALITY)
