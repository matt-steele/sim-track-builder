//! The boxes of the smaller decor kinds (T-267): signs, marshal furniture and light poles.

use super::LocalBox;
use crate::scenery::{Structure, StructureKind};

/// Thickness of a sign post, metres.
pub const SIGN_POST_M: f64 = 0.12;
/// Share of a braking board's height taken by the post below the board.
pub const BOARD_POST_SHARE: f64 = 0.4;
/// Share of a banner's height it hangs below its top edge: it fills the upper half.
pub const BANNER_DROP_SHARE: f64 = 0.5;
/// Thickness of a light pole, metres.
pub const POLE_THICKNESS_M: f64 = 0.4;
/// Height of a light pole's arm, metres.
pub const POLE_ARM_M: f64 = 0.3;

/// The whole footprint as one box of height `h`.
fn solid(s: &Structure) -> LocalBox {
    let (hw, hd) = (s.width_m / 2.0, s.depth_m / 2.0);
    LocalBox {
        u: (-hw, hw),
        v: (-hd, hd),
        y: (0.0, s.height_m),
    }
}

/// The boxes of `s`, which is one of the smaller kinds, in its own frame.
pub(super) fn boxes(s: &Structure) -> Vec<LocalBox> {
    let (hw, hd, h) = (s.width_m / 2.0, s.depth_m / 2.0, s.height_m);
    match s.kind {
        StructureKind::BrakingBoard => {
            // A post, then the board on top of it.
            let post = SIGN_POST_M.min(hw);
            let split = h * BOARD_POST_SHARE;
            vec![
                LocalBox {
                    u: (-post / 2.0, post / 2.0),
                    v: (-hd, hd),
                    y: (0.0, split),
                },
                LocalBox {
                    u: (-hw, hw),
                    v: (-hd, hd),
                    y: (split, h),
                },
            ]
        }
        StructureKind::Banner => vec![LocalBox {
            y: (h * BANNER_DROP_SHARE, h),
            ..solid(s)
        }],
        StructureKind::LightPole => {
            // A thin pole with an arm across the top.
            let pole = (POLE_THICKNESS_M / 2.0).min(hd);
            let arm = POLE_ARM_M.min(h / 2.0);
            vec![
                LocalBox {
                    u: (-pole, pole),
                    v: (-pole, pole),
                    y: (0.0, h),
                },
                LocalBox {
                    u: (-hw, hw),
                    v: (-pole, pole),
                    y: (h - arm, h),
                },
            ]
        }
        _ => vec![solid(s)],
    }
}

#[cfg(test)]
mod tests;
