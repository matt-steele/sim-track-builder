//! Stroke lettering for sign faces (T-269): digits, capitals and a few marks, each a few
//! polylines, so the editor draws exactly what a sign says with no font file or licence.
//! A glyph lives in a box [`GLYPH_WIDTH`] wide and 1 tall (`x` right, `y` down, in glyph
//! heights); [`text_strokes`] lays a string out left to right from `x = 0`.

mod digits;
mod letters;
mod letters_more;
mod round;

/// A glyph: its polylines, each a list of (x, y) points in the glyph's box.
pub type Glyph = &'static [&'static [(f64, f64)]];

/// Width of one glyph's box, in glyph heights.
pub const GLYPH_WIDTH: f64 = 0.6;
/// Space between neighbouring glyphs, in glyph heights.
pub const GLYPH_GAP: f64 = 0.18;
/// Characters of one line a face may hold, which keeps the lettering legible.
pub const MAX_FACE_CHARS: usize = 24;

/// The strokes of `c` (case ignored), or `None` for a space or a character with no glyph.
#[must_use]
pub fn glyph(c: char) -> Option<Glyph> {
    let c = c.to_ascii_uppercase();
    [
        digits::DIGITS,
        letters::STRAIGHT,
        letters_more::STRAIGHT_MORE,
        round::ROUND,
    ]
    .into_iter()
    .flatten()
    .find(|(k, _)| *k == c)
    .map(|(_, g)| *g)
}

/// Whether `c` can appear on a sign: it has a glyph, or is a space.
#[must_use]
pub fn can_draw(c: char) -> bool {
    c == ' ' || glyph(c).is_some()
}

/// Width of `text` in glyph heights.
#[must_use]
pub fn text_width(text: &str) -> f64 {
    let count = text.chars().count();
    count as f64 * GLYPH_WIDTH + count.saturating_sub(1) as f64 * GLYPH_GAP
}

/// Every polyline of `text`, laid out left to right from `x = 0`, in glyph heights.
/// Characters with no glyph (spaces too) leave their place empty.
#[must_use]
pub fn text_strokes(text: &str) -> Vec<Vec<[f64; 2]>> {
    text.chars()
        .enumerate()
        .filter_map(|(index, c)| Some((index, glyph(c)?)))
        .flat_map(|(index, strokes)| {
            // Each glyph is shifted right by the glyphs before it.
            let left = index as f64 * (GLYPH_WIDTH + GLYPH_GAP);
            strokes
                .iter()
                .map(move |line| line.iter().map(|&(x, y)| [x + left, y]).collect())
        })
        .collect()
}

#[cfg(test)]
mod tests;
