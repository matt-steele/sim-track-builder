## Lights a track with the physically based atmosphere (the default sky model): the scattering
## sky, a sun whose colour and strength follow its elevation through the air, ambient light from
## that sky, aerial haze that takes the sky's colour, and sun shadows that reach far enough for a
## driver. A package picks the older colour-gradient sky with `lighting.post.sky_model:
## "gradient"`. Features layer: the maths is in loader/atmosphere.gd, the shader in adapter/
extends RefCounted

const Atmosphere := preload("res://addons/stbg_runtime/loader/atmosphere.gd")

## The sky shader and the manifest names of the two sky models.
const SKY_SHADER_PATH := "res://addons/stbg_runtime/adapter/atmosphere_sky.gdshader"
const MODEL_ATMOSPHERE := "atmosphere"
const MODEL_GRADIENT := "gradient"
## Post keys this file reads, with their defaults.
const KEY_MODEL := "sky_model"
const KEY_TURBIDITY := "turbidity"
const KEY_SUN_STRENGTH := "sun_strength"
const KEY_CLOUD_COVER := "sky_cloud_cover"
const KEY_ALTITUDE := "altitude_m"
const KEY_VISIBILITY := "visibility_km"
const KEY_SHADOW_DISTANCE := "shadow_distance_m"
const DEFAULT_SUN_STRENGTH := 1.0
const DEFAULT_CLOUD_COVER := 0.3
const DEFAULT_ALTITUDE_M := 200.0
## Meteorological visibility of the default haze, kilometres. Fog density is 3.912 / visibility
## (Koschmieder: 2% contrast left at that distance).
const DEFAULT_VISIBILITY_KM := 14.0
const KOSCHMIEDER := 3.912
const METRES_PER_KM := 1000.0
## Ambient light comes wholly from the sky's radiance at its true strength.
const AMBIENT_ENERGY := 1.0
const AMBIENT_SKY_CONTRIBUTION := 1.0
## Haze takes its colour from the sky in the direction looked (aerial perspective), glows toward
## the sun, and leaves the sky itself to the scattering shader.
const FOG_AERIAL_PERSPECTIVE := 1.0
const FOG_SUN_SCATTER := 0.35
const FOG_SKY_AFFECT := 0.0
## Sun shadows: reach for a driver at speed, four cascades blended at their seams.
const DEFAULT_SHADOW_DISTANCE_M := 250.0
const SHADOW_SPLITS := [0.06, 0.18, 0.45]
const SHADOW_BLUR := 1.2
const SHADOW_NORMAL_BIAS := 1.5
## Sun bloom: a wide additive glow of only the brightest light (the sun disc, hot speculars), so
## the disc's hard edge melts into a halo as it does through a camera lens or an eye.
const KEY_BLOOM := "sun_bloom"
const KEY_BLOOM_THRESHOLD := "sun_bloom_threshold"
const DEFAULT_BLOOM := 1.0
const DEFAULT_BLOOM_THRESHOLD := 2.0
const BLOOM_HDR_SCALE := 2.0
## Weight of each of the seven glow levels, smallest blur first: the wide levels make the halo.
const BLOOM_LEVELS := [0.0, 0.0, 0.3, 0.6, 0.8, 0.7, 0.5]


## True when `post` asks for the physically based sky (it does unless it names the gradient).
static func wanted(post: Dictionary) -> bool:
	return str(post.get(KEY_MODEL, MODEL_ATMOSPHERE)) != MODEL_GRADIENT


## The haze of `post`, 1 to 10.
static func turbidity(post: Dictionary) -> float:
	return Atmosphere.clamp_turbidity(float(post.get(KEY_TURBIDITY, Atmosphere.DEFAULT_TURBIDITY)))


## Fog density per metre for the visibility `post` names (or the default haze).
static func fog_density(post: Dictionary) -> float:
	var km := maxf(float(post.get(KEY_VISIBILITY, DEFAULT_VISIBILITY_KM)), 0.1)
	return KOSCHMIEDER / (km * METRES_PER_KM)


## The scattering sky material, its constants copied from `Atmosphere` and its haze from `post`.
static func make_sky_material(post: Dictionary) -> ShaderMaterial:
	var material := ShaderMaterial.new()
	material.shader = load(SKY_SHADER_PATH) as Shader
	var values := {
		"planet_radius_m": Atmosphere.PLANET_RADIUS_M, "atmosphere_radius_m": Atmosphere.ATMOSPHERE_RADIUS_M,
		"rayleigh_beta": _vec(Atmosphere.RAYLEIGH_BETA), "rayleigh_scale_height_m": Atmosphere.RAYLEIGH_SCALE_HEIGHT_M,
		"mie_scattering": Atmosphere.MIE_SCATTERING, "mie_extinction": Atmosphere.MIE_EXTINCTION,
		"mie_scale_height_m": Atmosphere.MIE_SCALE_HEIGHT_M, "mie_asymmetry": Atmosphere.MIE_ASYMMETRY,
		"ozone_absorption": _vec(Atmosphere.OZONE_ABSORPTION), "ozone_peak_m": Atmosphere.OZONE_PEAK_M,
		"ozone_half_width_m": Atmosphere.OZONE_HALF_WIDTH_M, "sun_energy_top": Atmosphere.SUN_ENERGY_TOP,
		"sun_disc_deg": Atmosphere.SUN_DISC_DEG, "turbidity": turbidity(post),
		"viewer_altitude_m": float(post.get(KEY_ALTITUDE, DEFAULT_ALTITUDE_M)),
		"cloud_cover": float(post.get(KEY_CLOUD_COVER, DEFAULT_CLOUD_COVER)),
	}
	for key: String in values:
		material.set_shader_parameter(key, values[key])
	return material


## Puts the scattering sky, its ambient light and its haze on `environment`.
static func apply_environment(environment: Environment, post: Dictionary) -> void:
	if environment.sky == null:
		environment.sky = Sky.new()
	environment.sky.sky_material = make_sky_material(post)
	environment.background_mode = Environment.BG_SKY
	environment.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	environment.ambient_light_energy = AMBIENT_ENERGY
	environment.ambient_light_sky_contribution = AMBIENT_SKY_CONTRIBUTION
	environment.fog_enabled = true
	environment.fog_mode = Environment.FOG_MODE_EXPONENTIAL
	environment.fog_density = fog_density(post)
	environment.fog_aerial_perspective = FOG_AERIAL_PERSPECTIVE
	environment.fog_sun_scatter = FOG_SUN_SCATTER
	environment.fog_sky_affect = FOG_SKY_AFFECT
	apply_bloom(environment, post)


## The sun bloom `post` asks for (`sun_bloom` 0 turns it off).
static func apply_bloom(environment: Environment, post: Dictionary) -> void:
	var strength := float(post.get(KEY_BLOOM, DEFAULT_BLOOM))
	environment.glow_enabled = strength > 0.0
	environment.glow_intensity = strength
	environment.glow_bloom = 0.0
	environment.glow_blend_mode = Environment.GLOW_BLEND_MODE_ADDITIVE
	environment.glow_hdr_threshold = float(post.get(KEY_BLOOM_THRESHOLD, DEFAULT_BLOOM_THRESHOLD))
	environment.glow_hdr_scale = BLOOM_HDR_SCALE
	RenderingServer.environment_glow_set_use_bicubic_upscale(false)
	for level in range(BLOOM_LEVELS.size()):
		environment.set_glow_level(level, BLOOM_LEVELS[level])


## Sets the colour and energy of `sun` for the sun at `elevation_deg` under `post`.
static func apply_sun_light(sun: DirectionalLight3D, elevation_deg: float, post: Dictionary) -> void:
	var light := Atmosphere.sun_light(elevation_deg, float(post.get(KEY_ALTITUDE, DEFAULT_ALTITUDE_M)), turbidity(post), float(post.get(KEY_SUN_STRENGTH, DEFAULT_SUN_STRENGTH)))
	sun.light_color = light["colour"]
	sun.light_energy = light["energy"]
	sun.visible = light["energy"] > 0.0


## Four blended shadow cascades out to the distance `post` names.
static func apply_shadows(sun: DirectionalLight3D, post: Dictionary) -> void:
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS
	sun.directional_shadow_max_distance = float(post.get(KEY_SHADOW_DISTANCE, DEFAULT_SHADOW_DISTANCE_M))
	sun.directional_shadow_split_1 = SHADOW_SPLITS[0]
	sun.directional_shadow_split_2 = SHADOW_SPLITS[1]
	sun.directional_shadow_split_3 = SHADOW_SPLITS[2]
	sun.directional_shadow_blend_splits = true
	sun.shadow_blur = SHADOW_BLUR
	sun.shadow_normal_bias = SHADOW_NORMAL_BIAS


## A `Vector3` from a colour's channels (the shader takes plain vectors for coefficients).
static func _vec(colour: Color) -> Vector3:
	return Vector3(colour.r, colour.g, colour.b)
