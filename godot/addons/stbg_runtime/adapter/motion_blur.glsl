#[compute]
#version 450

// Motion blur for the .stbg runtime, first pass: each moving pixel averages the scene colour along
// its own motion over the shutter time, read from the renderer's velocity buffer, into a scratch
// image. Camera motion and moving objects blur in one pass; whatever moves with the camera (a
// cockpit) stays sharp. Still pixels (sky, far ground) write nothing, and the second pass
// (motion_blur_resolve.glsl) copies only the moving ones back, so they cost two velocity reads.

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 0) uniform sampler2D color_tex;
layout(set = 0, binding = 1) uniform sampler2D velocity_tex;
layout(rgba16f, set = 0, binding = 2) uniform restrict writeonly image2D scratch_image;

layout(push_constant, std430) uniform Params {
	vec2 size_px;      // Render size, pixels.
	float shutter;     // Share of the frame the shutter is open (0.5 is a 180 degree shutter).
	float max_px;      // Longest blur, pixels, so a very fast pan cannot smear the whole screen.
	float max_taps;    // Most colour reads along the blur.
	float min_px;      // Shorter motion than this is left sharp.
	float tap_px;      // Pixels of motion per tap: taps closer than this add nothing the jitter does not.
	float pad;
} params;

// Interleaved gradient noise (Jimenez 2014): a per-pixel offset for the taps, so a few taps
// read as fine grain instead of stepped ghost copies.
float tap_jitter(vec2 px) {
	return fract(52.9829189 * fract(dot(px, vec2(0.06711056, 0.00583715))));
}

void main() {
	ivec2 px = ivec2(gl_GlobalInvocationID.xy);
	if (px.x >= int(params.size_px.x) || px.y >= int(params.size_px.y)) {
		return;
	}
	vec2 uv = (vec2(px) + 0.5) / params.size_px;
	// Velocity is in UV units per frame; scale it to the shutter and measure it in pixels.
	vec2 motion = texelFetch(velocity_tex, px, 0).xy * params.shutter;
	float length_px = length(motion * params.size_px);
	if (length_px < params.min_px) {
		return;
	}
	if (length_px > params.max_px) {
		motion *= params.max_px / length_px;
		length_px = params.max_px;
	}
	// One tap per `tap_px` of motion, between two and the cap.
	int taps = int(clamp(ceil(length_px / params.tap_px), 2.0, params.max_taps));
	float jitter = tap_jitter(vec2(px));
	vec4 sum = texelFetch(color_tex, px, 0);
	float total = 1.0;
	for (int i = 0; i < taps; i++) {
		// Taps centred on the pixel, so the velocity's sign does not matter.
		float t = (float(i) + jitter) / float(taps) - 0.5;
		// Nearest texels: the per-pixel jitter already spreads the taps, so filtering buys nothing.
		ivec2 tap = clamp(ivec2((uv + motion * t) * params.size_px), ivec2(0), ivec2(params.size_px) - 1);
		// A tap that is itself still (in front, moving with the camera) adds little, so a moving
		// background does not drag a sharp foreground's colour into its streak.
		vec2 tap_motion = texelFetch(velocity_tex, tap, 0).xy * params.shutter * params.size_px;
		float weight = clamp(length(tap_motion) / length_px, 0.0, 1.0);
		sum += texelFetch(color_tex, tap, 0) * weight;
		total += weight;
	}
	imageStore(scratch_image, px, sum / total);
}
