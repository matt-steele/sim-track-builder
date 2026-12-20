## Physically based clear-sky atmosphere (single scattering, after Nishita 1993 and Hillaire 2020):
## the Earth constants shared by the sky shader and the sun light, and the sun's transmittance
## through the air, which gives the sun its colour and strength for any elevation. Engine-free
## maths: plain floats and `Color`, no scene types. Loader layer.
##
## Units: lengths in metres, scattering coefficients per metre. "Energy" is Godot's light energy,
## in which a white Lambert surface lit by a sun of energy e reflects e (Godot folds the 1/pi in),
## so the sky shader turns it into irradiance by multiplying by pi.
extends RefCounted

## Planet and atmosphere radii (Earth), metres.
const PLANET_RADIUS_M := 6360000.0
const ATMOSPHERE_RADIUS_M := 6460000.0
## Rayleigh (air molecule) scattering at sea level, per metre, for red, green and blue, and its scale height.
const RAYLEIGH_BETA := Color(5.802e-6, 13.558e-6, 33.1e-6)
const RAYLEIGH_SCALE_HEIGHT_M := 8000.0
## Mie (aerosol) scattering and extinction at sea level for a clear day (turbidity 1), and its scale height.
const MIE_SCATTERING := 3.996e-6
const MIE_EXTINCTION := 4.44e-6
const MIE_SCALE_HEIGHT_M := 1200.0
## Henyey-Greenstein asymmetry of aerosol scattering: strongly forward, the glow round the sun.
const MIE_ASYMMETRY := 0.8
## Ozone absorption per metre at the layer's peak (it makes the zenith deep blue at dusk), the
## peak's height and the half-width of its tent profile.
const OZONE_ABSORPTION := Color(0.650e-6, 1.881e-6, 0.085e-6)
const OZONE_PEAK_M := 25000.0
const OZONE_HALF_WIDTH_M := 15000.0
## Sun energy above the atmosphere. Picked so a clear noon gives about 2.9 at the ground, a
## comfortable exposure under AgX with exposure compensation 0.
const SUN_ENERGY_TOP := 3.2
## Angular diameter of the sun's disc, degrees.
const SUN_DISC_DEG := 0.53
## Turbidity range: 1 is a crisp mountain day, 10 a hazy summer afternoon.
const MIN_TURBIDITY := 1.0
const MAX_TURBIDITY := 10.0
## The default haze of a package that names none (a warm, slightly hazy afternoon, as in the
## visual references).
const DEFAULT_TURBIDITY := 3.0
## Steps along the sun ray when integrating its optical depth.
const TRANSMITTANCE_STEPS := 32
## White balance: the sun's colour is shown relative to a high sun's (eyes and cameras adapt to
## daylight), so a mid-afternoon sun reads golden rather than orange. 1 adapts fully to the
## reference, 0 shows the raw transmitted colour.
const WHITE_BALANCE_ELEVATION_DEG := 60.0
const WHITE_BALANCE_ADAPTATION := 1.0
## Luminance weights (Rec. 709) to reduce a colour to one brightness.
const LUMA := Color(0.2126, 0.7152, 0.0722)


## `turbidity` held to the supported range.
static func clamp_turbidity(turbidity: float) -> float:
	return clampf(turbidity, MIN_TURBIDITY, MAX_TURBIDITY)


## Distance in metres from a point `altitude_m` above the ground, looking up at `elevation_deg`,
## to the top of the atmosphere.
static func distance_to_top(altitude_m: float, elevation_deg: float) -> float:
	var r := PLANET_RADIUS_M + maxf(altitude_m, 0.0)
	var mu := sin(deg_to_rad(elevation_deg))
	# Ray-sphere: d = -r mu + sqrt(r^2 mu^2 + R_top^2 - r^2).
	var disc := r * r * (mu * mu - 1.0) + ATMOSPHERE_RADIUS_M * ATMOSPHERE_RADIUS_M
	return maxf(0.0, -r * mu + sqrt(maxf(disc, 0.0)))


## Ozone density (0 to 1) at `height_m`: a tent peaking at OZONE_PEAK_M.
static func ozone_density(height_m: float) -> float:
	return maxf(0.0, 1.0 - absf(height_m - OZONE_PEAK_M) / OZONE_HALF_WIDTH_M)


## Optical depth per colour channel from `altitude_m` toward `elevation_deg` to space, for `turbidity`.
## Returns `Color(r, g, b)` holding the optical depths (not colours).
static func optical_depth(altitude_m: float, elevation_deg: float, turbidity: float) -> Color:
	var length := distance_to_top(altitude_m, elevation_deg)
	var step := length / float(TRANSMITTANCE_STEPS)
	var r0 := PLANET_RADIUS_M + maxf(altitude_m, 0.0)
	var mu := sin(deg_to_rad(elevation_deg))
	var rayleigh := 0.0
	var mie := 0.0
	var ozone := 0.0
	# Midpoint rule along the ray; the height of each sample comes from the law of cosines.
	for index in TRANSMITTANCE_STEPS:
		var t := (float(index) + 0.5) * step
		var height := sqrt(r0 * r0 + t * t + 2.0 * r0 * t * mu) - PLANET_RADIUS_M
		rayleigh += exp(-height / RAYLEIGH_SCALE_HEIGHT_M) * step
		mie += exp(-height / MIE_SCALE_HEIGHT_M) * step
		ozone += ozone_density(height) * step
	var aerosol := MIE_EXTINCTION * clamp_turbidity(turbidity) * mie
	return Color(
		RAYLEIGH_BETA.r * rayleigh + aerosol + OZONE_ABSORPTION.r * ozone,
		RAYLEIGH_BETA.g * rayleigh + aerosol + OZONE_ABSORPTION.g * ozone,
		RAYLEIGH_BETA.b * rayleigh + aerosol + OZONE_ABSORPTION.b * ozone)


## Share of sunlight per colour that reaches `altitude_m` with the sun at `elevation_deg`.
## Below the horizon the planet blocks the sun and the result is black.
static func sun_transmittance(elevation_deg: float, altitude_m: float = 0.0, turbidity: float = DEFAULT_TURBIDITY) -> Color:
	if elevation_deg < -1.0:
		return Color(0.0, 0.0, 0.0)
	var depth := optical_depth(altitude_m, maxf(elevation_deg, 0.0), turbidity)
	return Color(exp(-depth.r), exp(-depth.g), exp(-depth.b))


## Brightness (luminance) of a colour.
static func luminance(colour: Color) -> float:
	return colour.r * LUMA.r + colour.g * LUMA.g + colour.b * LUMA.b


## `transmitted` divided by the reference sun's transmittance (by WHITE_BALANCE_ADAPTATION), as a
## colour whose channels keep their ratios; brightness is not normalised here.
static func white_balanced(transmitted: Color, altitude_m: float, turbidity: float) -> Color:
	var reference := sun_transmittance(WHITE_BALANCE_ELEVATION_DEG, altitude_m, turbidity)
	var k := WHITE_BALANCE_ADAPTATION
	return Color(
		transmitted.r / lerpf(1.0, reference.r, k),
		transmitted.g / lerpf(1.0, reference.g, k),
		transmitted.b / lerpf(1.0, reference.b, k))


## The sun light for `elevation_deg`: `{"colour": Color, "energy": float}`. The colour is the
## white-balanced transmittance with its brightest channel at 1 (a hue), the energy carries the
## brightness, scaled by `strength` (1 is physical).
static func sun_light(elevation_deg: float, altitude_m: float = 0.0, turbidity: float = DEFAULT_TURBIDITY, strength: float = 1.0) -> Dictionary:
	var transmitted := sun_transmittance(elevation_deg, altitude_m, turbidity)
	var brightness := luminance(transmitted)
	if brightness <= 0.0:
		return {"colour": Color(1.0, 1.0, 1.0), "energy": 0.0}
	var hue := white_balanced(transmitted, altitude_m, turbidity)
	# Hold the hue in display range: the brightest channel at most 1.
	var peak := maxf(hue.r, maxf(hue.g, hue.b))
	hue = Color(hue.r / peak, hue.g / peak, hue.b / peak)
	# The energy carries the transmitted brightness, so colour times energy keeps the true luminance.
	return {"colour": hue, "energy": SUN_ENERGY_TOP * brightness / luminance(hue) * strength}
