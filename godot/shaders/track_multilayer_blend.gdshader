// Track shader (T-057): the multilayer family, alpha-blended.
// Picked by stb-core::shading::ShaderVariant; see docs/shaders/AC_MAPPING.md.
shader_type spatial;
render_mode blend_mix, depth_draw_opaque, cull_back;
#define TRACK_ALPHA_BLEND
#include "res://shaders/track_multilayer.gdshaderinc"
