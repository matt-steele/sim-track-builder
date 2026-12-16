//! Where an elevation file's pixels lie on its map: the GeoTIFF tie point and pixel
//! scale, or its transformation matrix, reduced to an axis-aligned grid.

use super::error::DemError;

/// Shear or turn in a transformation matrix below this share of the pixel size counts as
/// none (files written by some tools carry rounding noise there).
const SHEAR_TOLERANCE: f64 = 1e-9;
/// Values in a GeoTIFF tie point: raster i, j, k then model x, y, z.
const TIEPOINT_LEN: usize = 6;
/// Values in a GeoTIFF transformation matrix (4 by 4, row by row).
const MATRIX_LEN: usize = 16;
/// The bottom row a transformation matrix without perspective has.
const AFFINE_ROW: [f64; 4] = [0.0, 0.0, 0.0, 1.0];

/// An axis-aligned pixel grid on a map: pixel corner `(col, row)` is at
/// `(x0 + col * dx, y0 + row * dy)` (`dy` is usually negative: rows run south).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Georef {
    /// Map x of the image's top-left corner.
    pub x0: f64,
    /// Map y of the image's top-left corner.
    pub y0: f64,
    /// Map x step per column.
    pub dx: f64,
    /// Map y step per row.
    pub dy: f64,
    /// Share of a pixel from its corner to where its value sits: 0.5 when the value is
    /// the pixel's (pixel is area), 0 when it is the corner's (pixel is point).
    pub value_offset: f64,
}

impl Georef {
    /// Builds the grid from a tie point and pixel scale, or a transformation matrix;
    /// `pixel_is_point` says where in its pixel each value sits.
    ///
    /// # Errors
    /// [`DemError::NoGeoreference`] when neither is there or they are unusable (a
    /// negative pixel scale, say), and [`DemError::Rotated`] for a turned, sheared or
    /// perspective matrix or several tie points (a warp).
    pub fn from_tags(
        tiepoint: Option<&[f64]>,
        scale: Option<&[f64]>,
        matrix: Option<&[f64]>,
        pixel_is_point: bool,
    ) -> Result<Self, DemError> {
        // Step 1: the corner and steps, from whichever form the file has.
        let (x0, y0, dx, dy) = match (tiepoint, scale, matrix) {
            // More than one tie point is a set of control points: a warp, not a grid.
            (Some(t), Some(_), _) if t.len() > TIEPOINT_LEN => return Err(DemError::Rotated),
            // Pixel scales are positive; rows run south by the format's definition.
            (Some(t), Some(s), _) if t.len() == TIEPOINT_LEN && s.len() >= 2 => {
                if s[0] <= 0.0 || s[1] <= 0.0 {
                    return Err(DemError::NoGeoreference);
                }
                (t[3] - t[0] * s[0], t[4] + t[1] * s[1], s[0], -s[1])
            }
            (_, _, Some(m)) if m.len() >= MATRIX_LEN => {
                let shear = m[1].abs().max(m[4].abs());
                if shear > SHEAR_TOLERANCE * m[0].abs().max(m[5].abs())
                    || m[12..MATRIX_LEN] != AFFINE_ROW
                {
                    return Err(DemError::Rotated);
                }
                (m[3], m[7], m[0], m[5])
            }
            _ => return Err(DemError::NoGeoreference),
        };
        // Step 2: every number must be usable and the steps non-zero.
        let usable = [x0, y0, dx, dy].iter().all(|v| v.is_finite()) && dx != 0.0 && dy != 0.0;
        if !usable {
            return Err(DemError::NoGeoreference);
        }
        Ok(Self {
            x0,
            y0,
            dx,
            dy,
            value_offset: if pixel_is_point { 0.0 } else { 0.5 },
        })
    }

    /// The fractional value index (column, row) at map point `(x, y)`: whole numbers fall
    /// exactly on a stored value.
    #[must_use]
    pub fn value_index(&self, x: f64, y: f64) -> (f64, f64) {
        // Undo the steps, then move from the corner to where values sit.
        (
            (x - self.x0) / self.dx - self.value_offset,
            (y - self.y0) / self.dy - self.value_offset,
        )
    }
}

#[cfg(test)]
mod tests;
