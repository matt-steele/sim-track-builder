//! Sculpting brushes: raise or lower the ground around a point with a soft edge.

use super::{Heightfield, TerrainError, smoothstep};

/// How a brush's strength fades from its centre to its edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Falloff {
    /// Eases out with zero slope at the centre and the edge (no visible rim).
    Smooth,
    /// Fades in a straight line (a cone).
    Linear,
}

/// A round brush.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Brush {
    /// Distance from the centre at which the brush has no effect, metres.
    pub radius_m: f64,
    /// How the strength fades towards the edge.
    pub falloff: Falloff,
}

impl Brush {
    /// Checks the radius is positive and finite.
    ///
    /// # Errors
    /// [`TerrainError::BadValue`] otherwise.
    pub fn validate(&self) -> Result<(), TerrainError> {
        if self.radius_m.is_finite() && self.radius_m > 0.0 {
            Ok(())
        } else {
            Err(TerrainError::BadValue)
        }
    }

    /// The brush's strength at `distance_m` from its centre: 1 at the centre,
    /// 0 at and beyond the radius.
    #[must_use]
    pub fn weight(&self, distance_m: f64) -> f64 {
        let s = (distance_m / self.radius_m).clamp(0.0, 1.0);
        match self.falloff {
            Falloff::Smooth => 1.0 - smoothstep(s),
            Falloff::Linear => 1.0 - s,
        }
    }
}

/// Raises the ground by `delta_m` at node `(col, row)`, fading out to the
/// brush's radius (a negative delta lowers it). Nodes past the grid edge are
/// skipped, so a brush can hang over the edge.
///
/// # Errors
/// [`TerrainError::BadValue`] for a bad brush or a delta that is not finite.
pub fn raise(
    hf: &mut Heightfield,
    node: (usize, usize),
    delta_m: f64,
    brush: &Brush,
) -> Result<(), TerrainError> {
    // Check the inputs, then visit only the nodes inside the brush's square.
    brush.validate()?;
    if !delta_m.is_finite() {
        return Err(TerrainError::BadValue);
    }
    let spec = *hf.spec();
    let reach = (brush.radius_m / spec.spacing_m).ceil() as usize;
    let centre = hf.node_position(node.0, node.1);
    let cols = node.0.saturating_sub(reach)..=(node.0 + reach).min(spec.cols - 1);
    for row in node.1.saturating_sub(reach)..=(node.1 + reach).min(spec.rows - 1) {
        for col in cols.clone() {
            // Horizontal distance only: brushes are round seen from above.
            let p = hf.node_position(col, row);
            let d = (p.x - centre.x).hypot(p.z - centre.z);
            let w = brush.weight(d);
            if w > 0.0 {
                hf.set_height(col, row, p.y + delta_m * w);
            }
        }
    }
    Ok(())
}

/// Moves node `(col, row)` to exactly `target_m`, carrying its neighbours along
/// with the brush's falloff. This is what the height handle calls while dragged.
/// Returns the change applied at the node.
///
/// # Errors
/// [`TerrainError::BadValue`] for a bad brush or a target that is not finite.
pub fn raise_to(
    hf: &mut Heightfield,
    node: (usize, usize),
    target_m: f64,
    brush: &Brush,
) -> Result<f64, TerrainError> {
    // The centre has weight 1, so raising by the difference lands it exactly.
    if !target_m.is_finite() {
        return Err(TerrainError::BadValue);
    }
    let delta = target_m - hf.height(node.0, node.1);
    raise(hf, node, delta, brush)?;
    Ok(delta)
}

#[cfg(test)]
mod tests;
