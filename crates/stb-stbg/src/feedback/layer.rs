//! Track-space layers (STBG-19): one float per road-grid cell, laid out exactly like the
//! road surface grid (`s` along the racing line, `t` across it), so a rubber or wear
//! texture lines up with the road it sits on. Values stay in 0 to 1 and export as an R8
//! texture the runtime's road shader samples.

use crate::manifest::RoadSurface;

/// The most a cell holds.
pub const MAX_VALUE: f32 = 1.0;
/// Bytes per exported texel (an R8 texture).
pub const TEXEL_MAX: f32 = 255.0;

/// One axis position: the two cells around it and the weight of the second.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Axis {
    low: u32,
    high: u32,
    weight: f32,
}

/// A 0 to 1 value per road-grid cell.
#[derive(Debug, Clone, PartialEq)]
pub struct TrackLayer {
    spec: RoadSurface,
    closed: bool,
    length_m: f64,
    cells: Vec<f32>,
}

impl TrackLayer {
    /// An empty layer on the grid `spec` describes. `length_m` is the racing line's length and
    /// `closed` whether `s` wraps at it.
    ///
    /// # Errors
    /// Refuses a grid with no columns or rows, a non-positive or non-finite spacing, and a
    /// non-positive or non-finite length, since the manifest may not have been checked.
    pub fn new(spec: &RoadSurface, closed: bool, length_m: f64) -> Result<Self, String> {
        if spec.columns < 1 || spec.rows < 1 {
            return Err(format!(
                "grid {} x {} has no cells",
                spec.columns, spec.rows
            ));
        }
        let positive = |v: f64| v.is_finite() && v > 0.0;
        if !positive(spec.along_spacing_m) || !positive(spec.across_spacing_m) {
            return Err("grid spacing must be positive and finite".into());
        }
        if !positive(length_m) {
            return Err(format!("length {length_m} must be positive and finite"));
        }
        Ok(Self {
            spec: spec.clone(),
            closed,
            length_m,
            cells: vec![0.0; spec.cells() as usize],
        })
    }

    /// The grid size, columns then rows.
    #[must_use]
    pub fn size(&self) -> (u32, u32) {
        (self.spec.columns, self.spec.rows)
    }

    /// The cell at `(column, row)`, or 0 outside the grid.
    #[must_use]
    pub fn cell(&self, column: u32, row: u32) -> f32 {
        if column >= self.spec.columns || row >= self.spec.rows {
            return 0.0;
        }
        self.cells[self.index(column, row)]
    }

    /// The array index of a cell, the same order as the road grid (`column * rows + row`).
    fn index(&self, column: u32, row: u32) -> usize {
        column as usize * self.spec.rows as usize + row as usize
    }

    /// Locates `s` between two columns, wrapping on a closed lap; `None` off an open track.
    fn along_axis(&self, s: f64) -> Option<Axis> {
        // Fold s into the lap, or refuse it past the ends of an open track.
        let s = if self.closed {
            s.rem_euclid(self.length_m)
        } else if (0.0..=self.length_m).contains(&s) {
            s
        } else {
            return None;
        };
        let spacing = self.spec.along_spacing_m;
        let last = self.spec.columns - 1;
        let low = ((s / spacing).floor() as u32).min(last);
        // The interval after the last column is short: it ends at the lap length.
        let (high, next_s) = if low < last {
            (low + 1, f64::from(low + 1) * spacing)
        } else if self.closed {
            (0, self.length_m)
        } else {
            (low, f64::from(low) * spacing + spacing)
        };
        let start = f64::from(low) * spacing;
        let weight = ((s - start) / (next_s - start)).clamp(0.0, 1.0) as f32;
        Some(Axis { low, high, weight })
    }

    /// Locates `t` between two rows; `None` outside the grid.
    fn across_axis(&self, t: f64) -> Option<Axis> {
        let position = (t - self.spec.across_min_m) / self.spec.across_spacing_m;
        let max = f64::from(self.spec.rows - 1);
        if !(0.0..=max).contains(&position) {
            return None;
        }
        let low = (position.floor() as u32).min(self.spec.rows.saturating_sub(2));
        let high = (low + 1).min(self.spec.rows - 1);
        let weight = (position - f64::from(low)) as f32;
        Some(Axis { low, high, weight })
    }

    /// Reads the layer at `(s, t)`, bilinear, or 0 outside the grid.
    #[must_use]
    pub fn sample(&self, s: f64, t: f64) -> f32 {
        let (Some(a), Some(b)) = (self.along_axis(s), self.across_axis(t)) else {
            return 0.0;
        };
        // Blend the four corners: rows first, then columns.
        let row_blend = |column: u32| {
            let lo = self.cell(column, b.low);
            lo + (self.cell(column, b.high) - lo) * b.weight
        };
        let first = row_blend(a.low);
        first + (row_blend(a.high) - first) * a.weight
    }

    /// Adds `amount` at `(s, t)`, shared between the four nearest cells by bilinear weight and
    /// capped at [`MAX_VALUE`]. Does nothing outside the grid or for a non-positive amount.
    pub fn deposit(&mut self, s: f64, t: f64, amount: f32) {
        let (Some(a), Some(b)) = (self.along_axis(s), self.across_axis(t)) else {
            return;
        };
        if amount <= 0.0 {
            return;
        }
        // Each corner gets its bilinear share.
        let corners = [
            (a.low, b.low, (1.0 - a.weight) * (1.0 - b.weight)),
            (a.low, b.high, (1.0 - a.weight) * b.weight),
            (a.high, b.low, a.weight * (1.0 - b.weight)),
            (a.high, b.high, a.weight * b.weight),
        ];
        for (column, row, share) in corners {
            let index = self.index(column, row);
            self.cells[index] = (self.cells[index] + amount * share).min(MAX_VALUE);
        }
    }

    /// Multiplies every cell by `factor` (0 to 1), so old marks fade.
    pub fn decay(&mut self, factor: f32) {
        let factor = factor.clamp(0.0, 1.0);
        for cell in &mut self.cells {
            *cell *= factor;
        }
    }

    /// Empties the layer.
    pub fn clear(&mut self) {
        self.cells.fill(0.0);
    }

    /// The layer as R8 texels for the runtime to upload: row by row, each row one cross-section
    /// line along the lap (`columns` texels wide, `rows` high), as an image wants them. The cells
    /// themselves are stored column by column like the road grid.
    #[must_use]
    pub fn to_r8(&self) -> Vec<u8> {
        let (columns, rows) = self.size();
        // Step 1: walk the image row by row, reading each cell from its column-major slot.
        (0..rows)
            .flat_map(|row| (0..columns).map(move |column| (column, row)))
            .map(|(column, row)| {
                let value = self.cells[self.index(column, row)];
                (value.clamp(0.0, MAX_VALUE) * TEXEL_MAX).round() as u8
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 4 columns 100 m apart on a 400 m closed lap, 3 rows 6 m apart from t = -6.
    fn spec() -> RoadSurface {
        RoadSurface {
            file: "physics/r.bin".into(),
            columns: 4,
            rows: 3,
            along_spacing_m: 100.0,
            across_min_m: -6.0,
            across_spacing_m: 6.0,
        }
    }

    fn closed() -> TrackLayer {
        TrackLayer::new(&spec(), true, 400.0).unwrap()
    }

    #[test]
    fn a_new_layer_is_empty_and_sized_like_the_grid() {
        let layer = closed();
        assert_eq!(layer.size(), (4, 3));
        assert_eq!(layer.cell(0, 0), 0.0);
        assert_eq!(layer.cell(9, 9), 0.0);
    }

    #[test]
    fn deposit_on_a_cell_centre_fills_that_cell() {
        let mut layer = closed();
        layer.deposit(100.0, 0.0, 0.5);
        assert_eq!(layer.cell(1, 1), 0.5);
        assert_eq!(layer.sample(100.0, 0.0), 0.5);
    }

    #[test]
    fn deposit_between_cells_shares_by_weight() {
        let mut layer = closed();
        layer.deposit(150.0, 0.0, 0.8);
        assert!((layer.cell(1, 1) - 0.4).abs() < 1e-6);
        assert!((layer.cell(2, 1) - 0.4).abs() < 1e-6);
        assert!((layer.sample(150.0, 0.0) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn values_cap_and_ignore_bad_deposits() {
        let mut layer = closed();
        layer.deposit(0.0, 0.0, 0.8);
        layer.deposit(0.0, 0.0, 0.8);
        assert_eq!(layer.cell(0, 1), MAX_VALUE);
        layer.deposit(0.0, 0.0, -1.0);
        layer.deposit(0.0, 99.0, 1.0);
        assert_eq!(layer.cell(0, 1), MAX_VALUE);
        assert_eq!(layer.cell(0, 0), 0.0);
    }

    #[test]
    fn a_closed_lap_wraps_and_blends_into_column_zero() {
        let mut layer = closed();
        layer.deposit(400.0 + 350.0, 0.0, 1.0);
        assert!((layer.cell(3, 1) - 0.5).abs() < 1e-6);
        assert!((layer.cell(0, 1) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn an_open_track_refuses_past_its_ends() {
        let mut layer = TrackLayer::new(&spec(), false, 300.0).unwrap();
        layer.deposit(301.0, 0.0, 1.0);
        layer.deposit(-1.0, 0.0, 1.0);
        assert_eq!(layer.sample(301.0, 0.0), 0.0);
        layer.deposit(300.0, 0.0, 1.0);
        assert_eq!(layer.cell(3, 1), 1.0);
    }

    #[test]
    fn decay_fades_and_clear_empties() {
        let mut layer = closed();
        layer.deposit(0.0, 0.0, 1.0);
        layer.decay(0.5);
        assert_eq!(layer.cell(0, 1), 0.5);
        layer.decay(2.0);
        assert_eq!(layer.cell(0, 1), 0.5);
        layer.clear();
        assert_eq!(layer.cell(0, 1), 0.0);
    }

    #[test]
    fn r8_export_scales_to_bytes_row_by_row() {
        let mut layer = closed();
        layer.deposit(100.0, 0.0, 1.0);
        let bytes = layer.to_r8();
        assert_eq!(bytes.len(), 12);
        // Cell (column 1, row 1) of a 4 x 3 grid is byte row * columns + column in an image.
        assert_eq!(bytes[4 + 1], 255);
        assert_eq!(bytes.iter().filter(|b| **b != 0).count(), 1);
    }

    #[test]
    fn new_refuses_unusable_grids_and_lengths() {
        let bad = |edit: &dyn Fn(&mut RoadSurface)| {
            let mut s = spec();
            edit(&mut s);
            TrackLayer::new(&s, true, 400.0).is_err()
        };
        assert!(bad(&|s| s.columns = 0));
        assert!(bad(&|s| s.rows = 0));
        assert!(bad(&|s| s.along_spacing_m = 0.0));
        assert!(bad(&|s| s.across_spacing_m = f64::NAN));
        assert!(TrackLayer::new(&spec(), true, 0.0).is_err());
        assert!(TrackLayer::new(&spec(), true, f64::INFINITY).is_err());
        assert!(TrackLayer::new(&spec(), false, -5.0).is_err());
    }
}
