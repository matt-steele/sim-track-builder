//! Wetness, soil and erosion maps from slope and flow.
//!
//! All three use the specific catchment area `a`: the water arriving per metre of
//! contour, `flow cells * spacing` (square metres per metre).

use super::{
    BARE_SLOPE_GRADIENT, DRY_SOIL_SHARE, DRY_TWI, Field, MAX_SOIL_DEPTH_M, MIN_SLOPE_GRADIENT,
    MIN_SOIL_DEPTH_M, WET_TWI,
};

/// Rise over run of a slope given in degrees, kept at least [`MIN_SLOPE_GRADIENT`].
fn gradient_of(slope_deg: f32) -> f64 {
    f64::from(slope_deg)
        .to_radians()
        .tan()
        .max(MIN_SLOPE_GRADIENT)
}

/// Specific catchment area of a node: `flow` cells of side `spacing_m`, per metre of contour.
fn catchment(flow_cells: f32, spacing_m: f64) -> f64 {
    f64::from(flow_cells) * spacing_m
}

/// Applies `f(slope degrees, flow cells)` to every node of two fields on the same grid.
fn combine(slope: &Field, flow: &Field, f: impl Fn(f32, f32) -> f64) -> Field {
    // Same grid by construction; the shorter of the two bounds the walk if not.
    let values = slope
        .values()
        .iter()
        .zip(flow.values())
        .map(|(&s, &a)| f(s, a) as f32)
        .collect();
    Field::new(*slope.spec(), values)
}

/// The topographic wetness index `ln(a / tan(slope))`: high in hollows and on flats where
/// water collects, low on dry spurs and steep ground.
#[must_use]
pub fn wetness_index(slope: &Field, flow: &Field, spacing_m: f64) -> Field {
    combine(slope, flow, |s, a| {
        (catchment(a, spacing_m) / gradient_of(s)).ln()
    })
}

/// The stream-power erosion index `ln(1 + a * tan(slope))`: high where lots of water
/// runs fast, so gullies form and plants are washed out.
#[must_use]
pub fn erosion_index(slope: &Field, flow: &Field, spacing_m: f64) -> Field {
    combine(slope, flow, |s, a| {
        (catchment(a, spacing_m) * gradient_of(s)).ln_1p()
    })
}

/// Estimated soil depth in metres: thin on steep ground, deep on gentle wet ground.
/// A rule of thumb (slope thins it, wetness thickens it), not a measurement; imported
/// soil maps would replace it.
#[must_use]
pub fn soil_depth(slope: &Field, twi: &Field) -> Field {
    // Slope sets the share kept (1 on level ground, 0 from `BARE_SLOPE_GRADIENT`), and
    // wetness scales it between `DRY_SOIL_SHARE` and 1.
    let values = slope
        .values()
        .iter()
        .zip(twi.values())
        .map(|(&s, &w)| {
            let steep = (f64::from(s).to_radians().tan() / BARE_SLOPE_GRADIENT).clamp(0.0, 1.0);
            let wet = ((f64::from(w) - DRY_TWI) / (WET_TWI - DRY_TWI)).clamp(0.0, 1.0);
            let share = (1.0 - steep) * (DRY_SOIL_SHARE + (1.0 - DRY_SOIL_SHARE) * wet);
            (MIN_SOIL_DEPTH_M + (MAX_SOIL_DEPTH_M - MIN_SOIL_DEPTH_M) * share) as f32
        })
        .collect();
    Field::new(*slope.spec(), values)
}

#[cfg(test)]
mod tests;
