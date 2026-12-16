//! Real ground imported from an elevation file (T-058) as the UI sees and edits it:
//! importing a file from disk, its summary for the Land terrain card, lining it up
//! (base height and shift), removing it, and a shaded picture of it for the map, so the
//! user can see the real valleys and ridges under the layout and the photo.

use std::fs::File;
use std::io::BufReader;

use stb_core::editor::GroundImport;
use stb_core::ground::ImportedGround;

use super::{Session, describe_error};

/// Direction the map's shading is lit from: north-west, as maps are by convention.
const LIGHT_FROM: [f64; 2] = [
    -std::f64::consts::FRAC_1_SQRT_2,
    std::f64::consts::FRAC_1_SQRT_2,
];
/// Height of the light above the horizon, as the sine and cosine of 45 degrees.
const LIGHT_HEIGHT: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// Exaggeration of the slopes in the shading, so gentle ground still shows.
const SHADE_EXAGGERATION: f64 = 3.0;
/// Colour of the lowest ground in the picture (green), red, green, blue 0 to 1.
const LOW_TINT: [f64; 3] = [0.36, 0.52, 0.30];
/// Colour of the highest ground (sandy brown).
const HIGH_TINT: [f64; 3] = [0.72, 0.60, 0.42];
/// How opaque the picture is over the map, 0 to 255.
const SHADE_ALPHA: u8 = 150;

/// The imported ground's settings and size, for the Land terrain card.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundView {
    /// The file's name.
    pub source: String,
    /// The real height that is 0 m in the track, metres.
    pub datum_m: f64,
    /// How far the ground is moved east and north, metres.
    pub shift: [f64; 2],
    /// Spacing of the kept heights, metres.
    pub spacing_m: f64,
    /// Nodes west to east and south to north.
    pub size: [usize; 2],
    /// Lowest and highest real height kept, metres.
    pub range_m: [f64; 2],
    /// The map rectangle the kept heights cover, as [`ground_rect`] gives it.
    pub rect: [f64; 4],
}

/// A shaded picture of the imported ground for the map.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundShade {
    /// Pixels across (west to east).
    pub width: usize,
    /// Pixels down (north to south).
    pub height: usize,
    /// RGBA bytes, row by row from the north-west corner.
    pub rgba: Vec<u8>,
    /// The map rectangle it covers, as [`ground_rect`] gives it.
    pub rect: [f64; 4],
}

/// The map rectangle `ground` covers, moved by its shift: west `x`, north `z`, east `x`,
/// south `z`, metres (plan north is world -z).
#[must_use]
pub fn ground_rect(ground: &ImportedGround) -> [f64; 4] {
    let g = &ground.grid;
    let (west, south) = (g.origin.0 + ground.shift.0, g.origin.1 + ground.shift.1);
    let east = west + g.spacing_m * (g.cols - 1) as f64;
    let north = south + g.spacing_m * (g.rows - 1) as f64;
    [west, -north, east, -south]
}

/// The summary of `ground`.
#[must_use]
pub fn ground_view(ground: &ImportedGround) -> GroundView {
    let g = &ground.grid;
    let top = g.low_m + g.step_m * f64::from(stb_core::ground::HEIGHT_LEVELS);
    GroundView {
        source: ground.source.clone(),
        datum_m: ground.datum_m,
        shift: [ground.shift.0, ground.shift.1],
        spacing_m: g.spacing_m,
        size: [g.cols, g.rows],
        range_m: [g.low_m, if g.step_m > 0.0 { top } else { g.low_m }],
        rect: ground_rect(ground),
    }
}

/// The shaded picture of `ground`: one pixel per kept height, lit from the north-west and
/// tinted from green (low) to brown (high).
#[must_use]
pub fn ground_shade(ground: &ImportedGround) -> GroundShade {
    // Step 1: each node's slope east and north from its neighbours.
    let g = &ground.grid;
    let (cols, rows) = (g.cols as isize, g.rows as isize);
    let (low, span) = (
        g.low_m,
        g.step_m * f64::from(stb_core::ground::HEIGHT_LEVELS),
    );
    let mut rgba = Vec::with_capacity(g.cols * g.rows * 4);
    for image_row in 0..rows {
        // The picture's top row is the grid's northmost.
        let row = rows - 1 - image_row;
        for col in 0..cols {
            let dx = (g.node(col + 1, row) - g.node(col - 1, row)) / (2.0 * g.spacing_m);
            let dy = (g.node(col, row + 1) - g.node(col, row - 1)) / (2.0 * g.spacing_m);
            // Step 2: light on the surface, then the tint by height.
            let (nx, ny) = (-dx * SHADE_EXAGGERATION, -dy * SHADE_EXAGGERATION);
            let lit = (nx * LIGHT_FROM[0] * LIGHT_HEIGHT
                + ny * LIGHT_FROM[1] * LIGHT_HEIGHT
                + LIGHT_HEIGHT)
                / (nx * nx + ny * ny + 1.0).sqrt();
            let share = if span > 0.0 {
                (g.node(col, row) - low) / span
            } else {
                0.5
            };
            for k in 0..3 {
                let tint = LOW_TINT[k] + (HIGH_TINT[k] - LOW_TINT[k]) * share;
                rgba.push((tint * (0.35 + 0.65 * lit.clamp(0.0, 1.0)) * 255.0).round() as u8);
            }
            rgba.push(SHADE_ALPHA);
        }
    }
    GroundShade {
        width: g.cols,
        height: g.rows,
        rgba,
        rect: ground_rect(ground),
    }
}

impl Session {
    /// The imported ground's summary, or None when the land starts from the flat plane.
    #[must_use]
    pub fn imported_ground(&self) -> Option<GroundView> {
        self.editor.document().imported_ground().map(ground_view)
    }

    /// The shaded picture of the imported ground for the map, or None without one.
    #[must_use]
    pub fn imported_ground_shade(&self) -> Option<GroundShade> {
        self.editor.document().imported_ground().map(ground_shade)
    }

    /// Imports the elevation file at `path` as the track's real ground (one undo step).
    ///
    /// # Errors
    /// The reason, as text, when the file cannot be opened or imported; nothing changes then.
    pub fn import_ground(&mut self, path: &str) -> Result<GroundImport, String> {
        // Step 1: only an ordinary file, checked before opening (opening a pipe or a
        // device could block the editor).
        let cannot = |e: std::io::Error| format!("cannot open the file: {e}");
        let meta = std::fs::metadata(path).map_err(cannot)?;
        if !meta.is_file() {
            return Err("cannot open the file: it is not an ordinary file".to_owned());
        }
        // Step 2: only the parts of the file the track needs are read, through a buffer.
        let file = File::open(path).map_err(cannot)?;
        let now = self.now();
        self.editor
            .import_ground(BufReader::new(file), path, now)
            .map_err(describe_error)
    }

    /// Sets the imported ground's base height (metres) and shift east and north (metres).
    /// One drag is one undo step.
    ///
    /// # Errors
    /// The reason, as text, without imported ground or for a value out of range.
    pub fn align_imported_ground(&mut self, datum_m: f64, shift: [f64; 2]) -> Result<(), String> {
        let now = self.now();
        self.editor
            .align_imported_ground(datum_m, (shift[0], shift[1]), now)
            .map_err(describe_error)
    }

    /// Removes the imported ground (one undo step).
    ///
    /// # Errors
    /// The reason, as text (none in practice).
    pub fn remove_imported_ground(&mut self) -> Result<(), String> {
        let now = self.now();
        self.editor
            .remove_imported_ground(now)
            .map_err(describe_error)
    }
}

#[cfg(test)]
mod tests;
