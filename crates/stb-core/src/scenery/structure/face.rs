//! What a decor item says and where it came from (T-267, T-269): a sign's face (its text
//! and colours) and the origin that tells Auto-place whether it may regenerate the item.

use serde::{Deserialize, Serialize};

use super::StructureKind;
use crate::scenery::glyphs::{MAX_FACE_CHARS, can_draw};

/// Length of a colour saved as `#rrggbb`.
const COLOUR_LEN: usize = 7;
/// Paper colour of a new sign face.
pub const DEFAULT_PAPER: &str = "#f5f5f5";
/// Ink colour of a new sign face.
pub const DEFAULT_INK: &str = "#111111";
/// Text of a new braking board.
pub const DEFAULT_BOARD_TEXT: &str = "100";
/// Text of a new banner.
pub const DEFAULT_BANNER_TEXT: &str = "START";

/// Who put an item on the track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum DecorOrigin {
    /// Placed or edited by the person; Auto-place never touches it.
    #[default]
    Hand,
    /// Made by Auto-place and not touched since; Auto-place may regenerate it.
    Auto,
}

impl DecorOrigin {
    /// Whether this is the default, which the save leaves out.
    #[must_use]
    pub fn is_default(&self) -> bool {
        *self == Self::Hand
    }
}

/// The words and colours on a sign.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SignFace {
    /// What it says: digits, capitals, space, `-`, `.` and `/`, up to [`MAX_FACE_CHARS`].
    pub text: String,
    /// Lettering colour, `#rrggbb`.
    pub ink: String,
    /// Background colour, `#rrggbb`.
    pub paper: String,
    /// The id of the picture a hoarding or banner shows instead of lettering (T-277);
    /// `None` for a drawn face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

impl SignFace {
    /// The face a new sign of `kind` starts with; `None` for kinds with no face.
    #[must_use]
    pub fn default_for(kind: StructureKind) -> Option<Self> {
        let text = match kind {
            StructureKind::BrakingBoard => DEFAULT_BOARD_TEXT,
            StructureKind::Banner => DEFAULT_BANNER_TEXT,
            StructureKind::Hoarding => "",
            _ => return None,
        };
        Some(Self {
            text: text.to_owned(),
            ink: DEFAULT_INK.to_owned(),
            paper: DEFAULT_PAPER.to_owned(),
            image: None,
        })
    }

    /// Whether the text can be drawn and both colours read.
    ///
    /// # Errors
    /// The words for the first problem found.
    pub fn check(&self) -> Result<(), &'static str> {
        if self.text.chars().count() > MAX_FACE_CHARS {
            return Err("sign text is too long");
        }
        if !self.text.chars().all(can_draw) {
            return Err("sign text may use only letters, digits, space, - . and /");
        }
        if !is_colour(&self.ink) || !is_colour(&self.paper) {
            return Err("sign colours must look like #rrggbb");
        }
        Ok(())
    }
}

/// Whether `s` is a colour written `#rrggbb`.
#[must_use]
pub fn is_colour(s: &str) -> bool {
    s.len() == COLOUR_LEN && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

#[cfg(test)]
mod tests;
