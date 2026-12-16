## Applies the core's light rig (stb-core::sky::light_rig) to the 3D preview's scene
## (T-SKY): the sun's direction, colour, strength and shadows; the sky shader's colours
## and clouds; ambient light taken from the sky; distance haze; and filmic tone mapping
## with exposure, contrast and saturation. All the numbers come from the rig, so the
## preview and Formula Libre light a track the same way; only how they are handed to
## the engine is here.
extends RefCounted

## How far from the camera the sun's shadows reach, metres (split into four cascades).
const SHADOW_DISTANCE_M := 900.0
## Pushes shadows off the surface a little so the road does not shadow itself.
const SHADOW_BIAS := 0.06
const SHADOW_NORMAL_BIAS := 1.5
## How much of the fog colour reaches the sky behind it (the sky has its own haze).
const FOG_SKY_AFFECT := 0.0
## The global shader parameter the track shaders read for overcast highlights.
const OVERCAST_GLOBAL := &"sky_overcast"
## Up, for orienting the sun.
const UP := Vector3.UP


## A colour from the rig's `[r, g, b]` list.
static func colour(rgb: Array) -> Color:
	return Color(rgb[0], rgb[1], rgb[2])


## The direction vector from the rig's `to_sun` list.
static func to_sun(rig: Dictionary) -> Vector3:
	var v: Array = rig["to_sun"]
	return Vector3(v[0], v[1], v[2]).normalized()


## Turns `sun` so its light shines from direction `toward` (a unit vector to the sun).
static func aim(sun: DirectionalLight3D, toward: Vector3) -> void:
	# A directional light shines along its -Z axis. Straight up or down needs another up vector.
	var up := Vector3.FORWARD if absf(toward.dot(UP)) > 0.999 else UP
	sun.transform = Transform3D(Basis.looking_at(-toward, up), Vector3.ZERO)


## Applies `rig` to the sun light, the environment and the sky material.
func apply(rig: Dictionary, env: Environment, sun: DirectionalLight3D) -> void:
	_apply_sun(rig, sun)
	_apply_sky(rig, env.sky.sky_material as ShaderMaterial)
	_apply_environment(rig, env)
	RenderingServer.global_shader_parameter_set(OVERCAST_GLOBAL, float(rig["overcast"]))


## The sun: where it is, its colour and strength, and how dark its shadows are.
func _apply_sun(rig: Dictionary, sun: DirectionalLight3D) -> void:
	aim(sun, to_sun(rig))
	sun.light_color = colour(rig["sun_colour"])
	sun.light_energy = rig["sun_energy"]
	sun.visible = float(rig["sun_energy"]) > 0.0
	sun.shadow_enabled = true
	sun.shadow_opacity = rig["shadow_opacity"]
	sun.shadow_bias = SHADOW_BIAS
	sun.shadow_normal_bias = SHADOW_NORMAL_BIAS
	sun.directional_shadow_max_distance = SHADOW_DISTANCE_M
	sun.directional_shadow_mode = DirectionalLight3D.SHADOW_PARALLEL_4_SPLITS


## The sky shader's colours and clouds.
func _apply_sky(rig: Dictionary, material: ShaderMaterial) -> void:
	material.set_shader_parameter("zenith_colour", colour(rig["zenith"]))
	material.set_shader_parameter("horizon_colour", colour(rig["horizon"]))
	material.set_shader_parameter("ground_colour", colour(rig["ground"]))
	material.set_shader_parameter("cloud_cover", rig["cloud_cover"])
	material.set_shader_parameter("cloud_lit", colour(rig["cloud_lit"]))
	material.set_shader_parameter("cloud_shade", colour(rig["cloud_shade"]))
	material.set_shader_parameter("sun_disc", rig["sun_disc"])


## Ambient light from the sky, haze and tone mapping.
func _apply_environment(rig: Dictionary, env: Environment) -> void:
	env.ambient_light_source = Environment.AMBIENT_SOURCE_SKY
	env.ambient_light_sky_contribution = 1.0
	env.ambient_light_energy = rig["ambient_energy"]
	env.fog_enabled = true
	env.fog_mode = Environment.FOG_MODE_EXPONENTIAL
	env.fog_density = rig["fog_density"]
	env.fog_light_color = colour(rig["horizon"])
	env.fog_sky_affect = FOG_SKY_AFFECT
	env.tonemap_mode = Environment.TONE_MAPPER_FILMIC
	env.tonemap_exposure = rig["exposure"]
	env.adjustment_enabled = true
	env.adjustment_contrast = rig["contrast"]
	env.adjustment_saturation = rig["saturation"]
