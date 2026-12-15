//! The road's shape across its width at one place along the lap: heights on fixed
//! columns from the left edge to the right edge, as fractions of the half-width.
//!
//! Every profile slice is evaluated on the same columns, so slices with different
//! point counts blend column by column (see [`ProfileBlend`](super::ProfileBlend)).
//! Between columns the shape is a straight line, which keeps it cheap to carry on
//! every road frame and exact at the columns.

/// Columns across the road, edges included. 25 puts one every 1/12 of the
/// half-width (0.83 m on a 20 m road), with one exactly on the centreline.
pub const PROFILE_COLUMNS: usize = 25;
/// Index of the centreline column.
const CENTRE_COLUMN: usize = PROFILE_COLUMNS / 2;

/// Position across the road of column `j`: −1 at the left edge, +1 at the right.
#[must_use]
pub fn column_u(j: usize) -> f64 {
    // Evenly spaced from edge to edge.
    -1.0 + 2.0 * j as f64 / (PROFILE_COLUMNS - 1) as f64
}

/// The shape across the road: a height at each column, as a fraction of the
/// half-width, so the shape keeps its slope when the road's width changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CrossProfile {
    /// Heights at [`column_u`] positions, fractions of the half-width.
    columns: [f64; PROFILE_COLUMNS],
}

impl Default for CrossProfile {
    /// Flat (approved choice 4: tracks without slices export as before).
    fn default() -> Self {
        Self::FLAT
    }
}

impl CrossProfile {
    /// A flat road: zero at every column.
    pub const FLAT: Self = Self {
        columns: [0.0; PROFILE_COLUMNS],
    };

    /// A profile from its column heights (fractions of the half-width).
    #[must_use]
    pub const fn from_columns(columns: [f64; PROFILE_COLUMNS]) -> Self {
        Self { columns }
    }

    /// The column heights, left edge first.
    #[must_use]
    pub const fn columns(&self) -> &[f64; PROFILE_COLUMNS] {
        &self.columns
    }

    /// Whether every column is zero.
    #[must_use]
    pub fn is_flat(&self) -> bool {
        self.columns.iter().all(|&h| h == 0.0)
    }

    /// The column segment holding `u` (clamped to the road) and the position within it.
    fn locate(u: f64) -> (usize, f64) {
        // Scale u to column units, then split into a whole segment and a fraction.
        let k = (u.clamp(-1.0, 1.0) + 1.0) * (PROFILE_COLUMNS - 1) as f64 / 2.0;
        let j = (k.floor() as usize).min(PROFILE_COLUMNS - 2);
        (j, k - j as f64)
    }

    /// Height at `u` (−1 left edge to +1 right edge), fraction of the half-width.
    /// Held at the edge value beyond the edges.
    #[must_use]
    pub fn value(&self, u: f64) -> f64 {
        // A straight line between the two columns either side.
        let (j, t) = Self::locate(u);
        self.columns[j] + (self.columns[j + 1] - self.columns[j]) * t
    }

    /// Smoothed rate of change of [`value`](Self::value) with `u` (towards the right
    /// edge), for normals: each column's slope is the central difference of its
    /// neighbours (one-sided at the edges), and between columns it blends linearly,
    /// so shading is smooth across the road rather than faceted. Zero beyond the edges.
    #[must_use]
    pub fn slope(&self, u: f64) -> f64 {
        // Beyond the road the shape is held level.
        if !(-1.0..=1.0).contains(&u) {
            return 0.0;
        }
        let (segment, along) = Self::locate(u);
        let (start, end) = (self.column_slope(segment), self.column_slope(segment + 1));
        start + (end - start) * along
    }

    /// Slope at column `j`, from its neighbours (one-sided at the edges).
    fn column_slope(&self, j: usize) -> f64 {
        // Column spacing in u is 2 / (columns − 1).
        let step = 2.0 / (PROFILE_COLUMNS - 1) as f64;
        let (lo, hi) = (j.saturating_sub(1), (j + 1).min(PROFILE_COLUMNS - 1));
        (self.columns[hi] - self.columns[lo]) / (step * (hi - lo) as f64)
    }

    /// The same shape moved up or down so the centreline column is zero.
    #[must_use]
    pub fn recentred(&self) -> Self {
        // Subtract the centre height from every column.
        let centre = self.columns[CENTRE_COLUMN];
        Self::from_columns(self.columns.map(|h| h - centre))
    }

    /// The shape `t` of the way from `self` to `other`, column by column.
    #[must_use]
    pub fn lerp(&self, other: &Self, t: f64) -> Self {
        // Blend each column on its own.
        let mut columns = self.columns;
        for (h, o) in columns.iter_mut().zip(other.columns) {
            *h += (o - *h) * t;
        }
        Self::from_columns(columns)
    }

    /// `u` and the metres per unit of `u` for a point `lateral` metres from the
    /// centre (positive left), on a road `left` and `right` metres either side.
    fn across(lateral: f64, left: f64, right: f64) -> (f64, f64) {
        // Each side scales by its own half-width; a zero-width side is all edge.
        let side = if lateral >= 0.0 { left } else { right };
        if side > 0.0 {
            (-lateral / side, side)
        } else {
            (-lateral.signum(), 0.0)
        }
    }

    /// Height in metres `lateral` metres from the centre (positive towards the left
    /// edge), on a road `left` and `right` metres either side. Heights scale by the
    /// mean half-width, so they meet at the centre even when the sides differ.
    #[must_use]
    pub fn height_at(&self, lateral: f64, left: f64, right: f64) -> f64 {
        // A fraction of the half-width at this point's u.
        let (u, _) = Self::across(lateral, left, right);
        self.value(u) * f64::midpoint(left, right)
    }

    /// Rise per metre towards the left edge at `lateral`, the slope of
    /// [`height_at`](Self::height_at). Zero beyond the edges or on a zero-width side.
    #[must_use]
    pub fn slope_at(&self, lateral: f64, left: f64, right: f64) -> f64 {
        // u falls as lateral rises (left is −1), hence the minus sign.
        let (u, side) = Self::across(lateral, left, right);
        if side > 0.0 {
            -self.slope(u) * f64::midpoint(left, right) / side
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests;
