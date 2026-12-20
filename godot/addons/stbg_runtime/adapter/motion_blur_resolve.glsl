#[compute]
#version 450

// Motion blur, second pass: copies the blurred pixels from the scratch image back over the frame's
// colour, only where the first pass wrote one (motion of at least `min_px`, the same test). Still
// pixels keep their colour and cost one velocity read.

layout(local_size_x = 8, local_size_y = 8, local_size_z = 1) in;

layout(set = 0, binding = 0) uniform sampler2D velocity_tex;
layout(rgba16f, set = 0, binding = 1) uniform restrict readonly image2D scratch_image;
layout(rgba16f, set = 0, binding = 2) uniform restrict writeonly image2D color_image;

// The same block as the blur pass, so the host packs one set of constants for both.
layout(push_constant, std430) uniform Params {
	vec2 size_px;
	float shutter;
	float max_px;
	float max_taps;
	float min_px;
	float tap_px;
	float pad;
} params;

void main() {
	ivec2 px = ivec2(gl_GlobalInvocationID.xy);
	if (px.x >= int(params.size_px.x) || px.y >= int(params.size_px.y)) {
		return;
	}
	vec2 motion = texelFetch(velocity_tex, px, 0).xy * params.shutter;
	if (length(motion * params.size_px) < params.min_px) {
		return;
	}
	imageStore(color_image, px, imageLoad(scratch_image, px));
}
