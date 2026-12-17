//! The racing line's g-loads (schema 0.1.4): lateral and longitudinal g at each point of
//! the line the AI drives, written as parallel arrays so a long lap stays small.

use serde_json::{Value, json};

use super::numbers::{DISTANCE_DIGITS, POSITION_DIGITS, round};
use crate::acdata::{AiError, AiParams, AiPoint, GRAVITY, fast_lane_points, run_points};
use crate::track::Centreline;
use crate::wear::point_loads;

/// Decimals kept for each g value: a thousandth of a g, finer than any tyre can feel.
pub const G_DIGITS: i32 = 3;
/// Decimals kept for target speed, m/s.
pub const SPEED_DIGITS: i32 = 2;

/// The racing line's loads for the contract's `racingLine`, from the line the export's
/// AI drives (`ai_line`), sampled with the export's own AI settings `params` so the
/// arrays match the `fast_lane.ai` written beside them. `None` when the line cannot
/// be sampled.
#[must_use]
pub fn racing_line(ai_line: &Centreline, params: &AiParams) -> Option<Value> {
    // Step 1: the AI points exactly as the export writes them.
    let open = ai_line.is_open();
    let points = sample(ai_line, params).ok()?;
    if points.len() < 2 {
        return None;
    }
    // Step 2: the loads at each point; longitudinal is signed (braking below zero).
    let loads = point_loads(&points, params, open);
    let g = |v: f64| json!(round(v, G_DIGITS));
    let lateral: Vec<Value> = points.iter().map(|p| g(f64::from(p.lateral_g))).collect();
    let longitudinal: Vec<Value> = loads.iter().map(|l| g(l.accel_g - l.braking_g)).collect();
    let speed: Vec<Value> = points
        .iter()
        .map(|p| json!(round(f64::from(p.speed), SPEED_DIGITS)))
        .collect();
    // Step 3: the points are evenly spaced, so one spacing replaces an `s` per point.
    let spacing = f64::from(points[1].distance - points[0].distance);
    Some(json!({
        "closed": !open,
        "count": points.len(),
        "spacingM": round(spacing, DISTANCE_DIGITS),
        "gravityMs2": GRAVITY,
        "positionsM": positions(&points),
        "speedMs": speed,
        "lateralG": lateral,
        "longitudinalG": longitudinal,
    }))
}

/// The AI points of `ai_line`, as the export writes them.
fn sample(ai_line: &Centreline, params: &AiParams) -> Result<Vec<AiPoint>, AiError> {
    if ai_line.is_open() {
        run_points(ai_line.frames(), params)
    } else {
        fast_lane_points(ai_line, params)
    }
}

/// The points' positions as one flat list `x0, y0, z0, x1, ...`.
fn positions(points: &[AiPoint]) -> Vec<Value> {
    points
        .iter()
        .flat_map(|p| [p.position.x, p.position.y, p.position.z])
        .map(|v| json!(round(v, POSITION_DIGITS)))
        .collect()
}

#[cfg(test)]
mod tests;
