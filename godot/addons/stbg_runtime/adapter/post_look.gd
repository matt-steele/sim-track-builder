## Applies the manifest's optional `lighting.post` block (post-processing and light strength)
## to an `Environment` and the sun. Every key is optional and defaults to the look before the
## block existed, so a package without it renders as it always did. Passes the renderer
## cannot draw (SSAO, SSR and volumetric fog outside Forward+) are skipped, not errors.
extends RefCounted

const EngineAdapter := preload("res://addons/stbg_runtime/adapter/engine_adapter.gd")
## The runtime sky shader and the manifest keys that name its uniforms.
const SKY_SHADER_PATH := "res://addons/stbg_runtime/adapter/sky.gdshader"
const SKY_COLOUR_KEYS := {"sky_top_color": "sky_top_colour", "sky_horizon_color": "sky_horizon_colour", "ground_horizon_color": "ground_colour"}
const SKY_NUMBER_KEYS := {"sky_cloud_cover": "cloud_cover", "sun_disc_deg": "sun_disc_deg"}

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
## Share of ambient light taken from the sky when an ambient colour is given.
const DEFAULT_AMBIENT_SKY_CONTRIBUTION := 0.5
const DEFAULT_ADJUSTMENT := 1.0
## How much the distance fog tints the sky. Godot treats the sky as infinitely far, so at its own
## default (1.0) any fog paints the whole sky in the fog colour; a little keeps a haze at the horizon.
const DEFAULT_FOG_SKY_AFFECT := 0.2
## Cheap defaults for the costly passes (the reviewer measured SSAO and volumetric fog at full
## cost cutting 1% lows from 233 to 85 fps).
const DEFAULT_FOG_RANGE_M := 80.0
const DEFAULT_FOG_GRID := 48
const DEFAULT_SSAO_QUALITY := "low"
## Occlusion quality by the manifest's names.
const SSAO_QUALITIES := {
	"very_low": RenderingServer.ENV_SSAO_QUALITY_VERY_LOW,
	"low": RenderingServer.ENV_SSAO_QUALITY_LOW,
	"medium": RenderingServer.ENV_SSAO_QUALITY_MEDIUM,
	"high": RenderingServer.ENV_SSAO_QUALITY_HIGH,
}
## SSAO adaptive-sampling target, blur passes and the fade-out distances in metres.
const SSAO_ADAPTIVE_TARGET := 0.5
const SSAO_BLUR_PASSES := 1
const SSAO_FADE_FROM_M := 50.0
const SSAO_FADE_TO_M := 300.0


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
	apply_ambient_colour(environment, post)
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
	environment.fog_sky_affect = float(value(post, "fog_sky_affect", DEFAULT_FOG_SKY_AFFECT))
	var volumetric := float(value(post, "volumetric_fog_density", 0.0))
	environment.volumetric_fog_enabled = volumetric > 0.0 and forward_plus
	environment.volumetric_fog_density = volumetric
	environment.volumetric_fog_length = float(value(post, "volumetric_fog_range_m", DEFAULT_FOG_RANGE_M))
	if forward_plus:
		apply_server_quality(post)


## Mixes a flat ambient colour into the sky's ambient light when `post` gives `ambient_color`, so
## shadows under a blue sky can take a warm bounce instead of going navy.
static func apply_ambient_colour(environment: Environment, post: Dictionary) -> void:
	if not post.has("ambient_color"):
		return
	environment.ambient_light_color = colour(post["ambient_color"])
	environment.ambient_light_sky_contribution = float(value(post, "ambient_sky_contribution", DEFAULT_AMBIENT_SKY_CONTRIBUTION))


## Sets the renderer-wide occlusion quality and volumetric fog grid from `post` (these are
## settings of the rendering server, shared by every environment).
static func apply_server_quality(post: Dictionary) -> void:
	var quality: int = SSAO_QUALITIES.get(value(post, "ssao_quality", DEFAULT_SSAO_QUALITY), RenderingServer.ENV_SSAO_QUALITY_LOW)
	RenderingServer.environment_set_ssao_quality(quality, bool(value(post, "ssao_half_res", true)), SSAO_ADAPTIVE_TARGET, SSAO_BLUR_PASSES, SSAO_FADE_FROM_M, SSAO_FADE_TO_M)
	var grid := int(value(post, "volumetric_fog_grid", DEFAULT_FOG_GRID))
	RenderingServer.environment_set_volumetric_fog_volume_size(grid, grid)


## Applies the sun-related part of `post` to `sun` (shadow reach; its energy is set by the time of day).
static func apply_sun(sun: DirectionalLight3D, post: Dictionary) -> void:
	sun.directional_shadow_max_distance = float(value(post, "shadow_distance_m", DEFAULT_SHADOW_DISTANCE_M))


## Sets the sky colours and the sun colour from `post` where it gives them; keys it leaves out keep
## the runtime's own colours. Giving any sky colour or cloud key switches the sky to the sky shader
## (gradient, clouds, sun disc), replacing a panorama sky, which cannot take colours.
static func apply_colours(environment: Environment, sun: DirectionalLight3D, post: Dictionary) -> void:
	if environment.sky != null and _wants_sky_shader(post):
		environment.sky.sky_material = make_sky_material(environment.sky.sky_material, post)
	if post.has("sun_color"):
		sun.light_color = colour(post["sun_color"])


## True when `post` names a sky colour or a cloud setting.
static func _wants_sky_shader(post: Dictionary) -> bool:
	for key: String in SKY_COLOUR_KEYS:
		if post.has(key):
			return true
	for key: String in SKY_NUMBER_KEYS:
		if post.has(key):
			return true
	return false


## A sky `ShaderMaterial` seeded from the colours of a procedural `previous` sky (if it is one) and
## then set from `post`.
static func make_sky_material(previous: Material, post: Dictionary) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(SKY_SHADER_PATH) as Shader
	if previous is ProceduralSkyMaterial:
		material.set_shader_parameter("sky_top_colour", previous.sky_top_color)
		material.set_shader_parameter("sky_horizon_colour", previous.sky_horizon_color)
		material.set_shader_parameter("ground_colour", previous.ground_horizon_color)
	for key: String in SKY_COLOUR_KEYS:
		if post.has(key):
			material.set_shader_parameter(SKY_COLOUR_KEYS[key], colour(post[key]))
	for key: String in SKY_NUMBER_KEYS:
		if post.has(key):
			material.set_shader_parameter(SKY_NUMBER_KEYS[key], float(post[key]))
	return material


## A `Color` from a manifest RGB triple.
static func colour(rgb: Array) -> Color:
	return Color(rgb[0], rgb[1], rgb[2])


## Applies every part of `post` to `environment` and `sun`.
static func apply(environment: Environment, sun: DirectionalLight3D, post: Dictionary) -> void:
	apply_tonemap(environment, post)
	apply_passes(environment, post)
	apply_sun(sun, post)
	apply_colours(environment, sun, post)
