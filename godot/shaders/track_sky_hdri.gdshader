// Photographic sky for the track preview (T-202): an equirectangular HDRI panorama
// turned about the vertical axis so its own sun sits where the track's sun is (the core
// gives the turn, `yaw_deg`; see stb-core::sky::hdri). The picture's centre faces north
// (-z) and it runs clockwise seen from above, the way the core measured each photo's
// sun. Below the horizon the sky fades to the ground colour, as the procedural sky does.
// The sun and sky lighting of the scene come from the rig, not from this shader.
shader_type sky;

uniform sampler2D panorama : filter_linear;
// Degrees to turn the picture clockwise seen from above.
uniform float yaw_deg = 0.0;
// Brightness scale of the picture.
uniform float sky_energy = 1.0;
uniform vec3 ground_colour : source_color = vec3(0.30, 0.32, 0.30);
// How quickly the ground colour takes over below the horizon.
const float GROUND_FADE = 8.0;
// The sun in a photo is thousands of times brighter than its sky. Where the sky lights
// the scene (the cubemap pass) the brightest value is held to this, so the sun's spike
// does not flood the ambient light; the sun's own light is the scene's sun.
const float AMBIENT_CLAMP = 8.0;
const float TAU_F = 6.28318530718;
const float PI_F = 3.14159265359;

// The picture's colour toward `dir` (a unit vector, y up, north -z), turned by the yaw.
vec3 photo(vec3 dir) {
	// Bearing clockwise from north, then back into the picture's own bearing.
	float bearing = atan(dir.x, -dir.z) - radians(yaw_deg);
	vec2 uv = vec2(bearing / TAU_F + 0.5, acos(clamp(dir.y, -1.0, 1.0)) / PI_F);
	// Wrap sideways; level 0 avoids a mip seam where the angle wraps.
	uv.x = fract(uv.x);
	return textureLod(panorama, uv, 0.0).rgb * sky_energy;
}

void sky() {
	// The photo above the horizon; at and below it, the photo's horizon row.
	float up = EYEDIR.y;
	vec3 colour = photo(normalize(vec3(EYEDIR.x, max(up, 0.0), EYEDIR.z)));
	if (AT_CUBEMAP_PASS) {
		colour = min(colour, vec3(AMBIENT_CLAMP));
	}
	// Fade to the ground colour below the horizon.
	colour = mix(colour, ground_colour, clamp(-up * GROUND_FADE, 0.0, 1.0));
	COLOR = colour;
}
