//! Which of our Godot track shaders draws a `.kn5` material (T-057).
//!
//! AC has dozens of track shaders; ours fold them into two families (plain lit and
//! multilayer), each drawn opaque, alpha-tested or alpha-blended. Godot fixes the
//! blend at compile time, so each family and alpha mode is its own small shader
//! file that sets a define and includes the family's shared body.

use crate::kn5::Material;

/// Prefix of AC's multilayer shaders (`ksMultilayer`, `ksMultilayer_fresnel_nm`, ...).
const MULTILAYER_PREFIX: &str = "ksMultilayer";
/// AC blend mode for alpha blending.
const BLEND_MODE_ALPHA: u8 = 1;
/// AC blend mode for alpha to coverage, which we draw as alpha-tested.
const BLEND_MODE_COVERAGE: u8 = 2;
/// Folder of the Godot track shaders, as a Godot resource path.
pub const SHADER_DIR: &str = "res://shaders/";

/// A family of AC shaders that one Godot shader body draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderFamily {
    /// The per-pixel family: `ksPerPixel` and its variants (`AT`, `Alpha`,
    /// `Reflection`, `NM`, `MultiMap`), `ksFlags`, `ksTree`, `ksGrass`, and any AC
    /// shader we do not know, which falls back here.
    Lit,
    /// `ksMultilayer*`: four tiled detail textures mixed by a mask's channels.
    Multilayer,
}

impl ShaderFamily {
    /// The family that draws AC shader `shader`; unknown shaders are drawn as [`Self::Lit`].
    #[must_use]
    pub fn of(shader: &str) -> Self {
        if shader.starts_with(MULTILAYER_PREFIX) {
            Self::Multilayer
        } else {
            Self::Lit
        }
    }

    /// The family's name in shader file names.
    #[must_use]
    pub const fn file_stem(self) -> &'static str {
        match self {
            Self::Lit => "track_lit",
            Self::Multilayer => "track_multilayer",
        }
    }
}

/// How a material's alpha is used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlphaMode {
    /// Alpha is ignored.
    Opaque,
    /// Pixels under the alpha reference are cut out (AC's alpha test, and alpha to coverage).
    Cutout,
    /// Alpha blends with what is behind.
    Blend,
}

impl AlphaMode {
    /// The alpha mode of `material`, from its blend mode and alpha test flag.
    #[must_use]
    pub fn of(material: &Material) -> Self {
        // Blending wins over the test flag; coverage is drawn as a cutout.
        if material.blend_mode == BLEND_MODE_ALPHA {
            Self::Blend
        } else if material.alpha_tested || material.blend_mode == BLEND_MODE_COVERAGE {
            Self::Cutout
        } else {
            Self::Opaque
        }
    }

    /// The suffix of this mode's shader files (none for opaque).
    #[must_use]
    pub const fn file_suffix(self) -> &'static str {
        match self {
            Self::Opaque => "",
            Self::Cutout => "_cutout",
            Self::Blend => "_blend",
        }
    }
}

/// One Godot track shader: a family drawn in one alpha mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShaderVariant {
    /// Which shader body.
    pub family: ShaderFamily,
    /// How alpha is used.
    pub alpha: AlphaMode,
}

impl ShaderVariant {
    /// The variant that draws `material`.
    #[must_use]
    pub fn of(material: &Material) -> Self {
        Self {
            family: ShaderFamily::of(&material.shader),
            alpha: AlphaMode::of(material),
        }
    }

    /// The Godot resource path of this variant's shader, such as
    /// `res://shaders/track_lit_cutout.gdshader`.
    #[must_use]
    pub fn resource_path(self) -> String {
        format!(
            "{SHADER_DIR}{}{}.gdshader",
            self.family.file_stem(),
            self.alpha.file_suffix()
        )
    }
}

#[cfg(test)]
mod tests;
