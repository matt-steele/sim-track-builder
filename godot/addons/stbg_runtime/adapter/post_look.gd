## Applies the manifest's optional `lighting.post` block (post-processing and light strength)
## to an `Environment` and the sun. Every key is optional and defaults to the look before the
## block existed, so a package without it renders as it always did. Passes the renderer
## cannot draw (SSAO, SSR and volumetric fog outside Forward+) are skipped, not errors.
extends RefCounted

const EngineAdapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")

## Tone mappers by the manifest's names.
const TONEMAPS := {
	"linear": Environment.TONE_MAPPER_LINEAR,
	"reinhard": Environment.TONE_MAPPER_REINHARDT,
	"filmic": Environment.TONE_MAPPER_FILMIC,
	"aces": Environment.TONE_MAPPER_ACES,
	"agx": Environment.TONE_MAPPER_AGX,
}
## Defaults, equal to the runtime's look before the block existed.
const DEFAULT_TONEMAP := "filmic"
const DEFAULT_TONEMAP_WHITE := 1.0
const DEFAULT_SUN_ENERGY := 0.9
const DEFAULT_AMBIENT_ENERGY := 0.4
const DEFAULT_SHADOW_DISTANCE_M := 100.0
const DEFAULT_SSAO_RADIUS_M := 1.0
const DEFAULT_GLOW_THRESHOLD := 1.0
const DEFAULT_ADJUSTMENT := 1.0
## Volumetric fog reach in metres (how far froxels extend).
const VOLUMETRIC_FOG_LENGTH_M := 200.0


## A value of `post` by `key`, or `fallback` when the block does not set it.
static func value(post: Dictionary, key: String, fallback: Variant) -> Variant:
	return post.get(key, fallback)


## The sun's full-strength light energy under `post`.
static func sun_energy(post: Dictionary) -> float:
	return float(value(post, "sun_energy", DEFAULT_SUN_ENERGY))


## Applies the tone mapper and adjustments of `post` to `environment`; `exposure_ev` still scales it.
static func apply_tonemap(environment: Environment, post: Dictionary) -> void:
	var name: String = value(post, "tonemap", DEFAULT_TONEMAP)
	environment.tonemap_mode = TONEMAPS.get(name, TONEMAPS[DEFAULT_TONEMAP])
	environment.tonemap_white = float(value(post, "tonemap_white", DEFAULT_TONEMAP_WHITE))
	# Colour adjustments run only when one of them differs from neutral.
	var brightness := float(value(post, "brightness", DEFAULT_ADJUSTMENT))
	var contrast := float(value(post, "contrast", DEFAULT_ADJUSTMENT))
	var saturation := float(value(post, "saturation", DEFAULT_ADJUSTMENT))
	environment.adjustment_enabled = not (is_equal_approx(brightness, 1.0) and is_equal_approx(contrast, 1.0) and is_equal_approx(saturation, 1.0))
	environment.adjustment_brightness = brightness
	environment.adjustment_contrast = contrast
	environment.adjustment_saturation = saturation


## Applies ambient light, occlusion, glow, reflections and fog passes of `post` to `environment`.
static func apply_passes(environment: Environment, post: Dictionary) -> void:
	environment.ambient_light_energy = float(value(post, "ambient_energy", DEFAULT_AMBIENT_ENERGY))
	var forward_plus := EngineAdapter.supports_sdfgi()
	# Ambient occlusion and reflections exist only in Forward+.
	var ssao := float(value(post, "ssao_intensity", 0.0))
	environment.ssao_enabled = ssao > 0.0 and forward_plus
	environment.ssao_intensity = ssao
	environment.ssao_radius = float(value(post, "ssao_radius_m", DEFAULT_SSAO_RADIUS_M))
	environment.ssr_enabled = bool(value(post, "ssr", false)) and forward_plus
	# Glow works in every renderer.
	var glow := float(value(post, "glow_intensity", 0.0))
	environment.glow_enabled = glow > 0.0
	environment.glow_intensity = glow
	environment.glow_hdr_threshold = float(value(post, "glow_threshold", DEFAULT_GLOW_THRESHOLD))
	# Fog passes: sky-tinted distance and froxel volumetric fog.
	environment.fog_aerial_perspective = float(value(post, "fog_aerial_perspective", 0.0))
	var volumetric := float(value(post, "volumetric_fog_density", 0.0))
	environment.volumetric_fog_enabled = volumetric > 0.0 and forward_plus
	environment.volumetric_fog_density = volumetric
	environment.volumetric_fog_length = VOLUMETRIC_FOG_LENGTH_M


## Applies the sun-related part of `post` to `sun` (shadow reach; its energy is set by the time of day).
static func apply_sun(sun: DirectionalLight3D, post: Dictionary) -> void:
	sun.directional_shadow_max_distance = float(value(post, "shadow_distance_m", DEFAULT_SHADOW_DISTANCE_M))


## Applies every part of `post` to `environment` and `sun`.
static func apply(environment: Environment, sun: DirectionalLight3D, post: Dictionary) -> void:
	apply_tonemap(environment, post)
	apply_passes(environment, post)
	apply_sun(sun, post)
