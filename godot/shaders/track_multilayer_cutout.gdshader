// Track shader (T-057): the multilayer family, alpha-tested (cut out below ks_alpha_ref).
// Picked by stb-core::shading::ShaderVariant; see docs/shaders/AC_MAPPING.md.
shader_type spatial;
render_mode cull_back;
#define TRACK_ALPHA_CUTOUT
#include "res://shaders/track_multilayer.gdshaderinc"
