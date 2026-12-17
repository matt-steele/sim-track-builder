//! The drivable off-track areas: where the author put each boundary point, and the
//! boundary the core solved from them.

use serde_json::{Value, json};

use super::laps::Laps;
use super::numbers::{POSITION_DIGITS, name_of, round, vec3};
use crate::editor::Editor;
use crate::editor::ExportDetail;
use crate::export::ExportError;
use crate::ground::{AreaOutline, BoundaryPoint, GroundVertex, RunoffArea};
use crate::pit::Side;
use crate::track::Centreline;

/// The areas, each with its boundary points on the road's frames and, when the core
/// could resolve it, the solved boundary.
///
/// # Errors
/// [`ExportError`] for an area that cannot be built, or a station off the layout.
pub fn areas(
    editor: &Editor,
    laps: &Laps,
    detail: &ExportDetail,
) -> Result<Vec<Value>, ExportError> {
    // The core's own solved boundaries, by area id.
    let solved = editor.area_outlines(&detail.surface)?;
    editor
        .document()
        .runoff_areas()
        .iter()
        .map(|area| {
            let resolved = solved.iter().find(|o| o.id == area.id);
            area_json(area, laps, &detail.road, resolved)
        })
        .collect()
}

/// One area as JSON.
fn area_json(
    area: &RunoffArea,
    laps: &Laps,
    road: &Centreline,
    resolved: Option<&AreaOutline>,
) -> Result<Value, ExportError> {
    // Step 1: the author's boundary points, placed on the road's frames.
    let outline = area
        .points
        .iter()
        .map(|p| outline_point(area, p, laps, road))
        .collect::<Result<Vec<_>, _>>()?;
    // Step 2: the fields every area has.
    let mut out = json!({
        "id": area.id,
        "surface": name_of(&area.surface),
        "side": name_of(&area.side),
        "layer": area.layer,
        "outline": outline,
    });
    // Step 3: a name when it has one, and the solved boundary when there is one.
    if !area.name.is_empty() {
        out["name"] = json!(area.name);
    }
    if let Some(r) = resolved {
        out["resolved"] = json!({"seam": ring(&r.seam), "outer": ring(&r.outer)});
    }
    Ok(out)
}

/// A solved ring in the kn5 world frame: plan y is minus z.
fn ring(vertices: &[GroundVertex]) -> Vec<Value> {
    vertices
        .iter()
        .map(|v| vec3([v.x, v.height_m, -v.y], POSITION_DIGITS))
        .collect()
}

/// A boundary point: its station, offset from the road edge, and where that is in the world.
fn outline_point(
    area: &RunoffArea,
    point: &BoundaryPoint,
    laps: &Laps,
    road: &Centreline,
) -> Result<Value, ExportError> {
    // Step 1: the road frame at the point's station.
    let s = laps.station_s(&point.at)?;
    let frame = road.sample_at(s);
    // Step 2: out from the road edge on the area's side.
    let (sign, half) = match area.side {
        Side::Left => (1.0, frame.half_width_left),
        Side::Right => (-1.0, frame.half_width_right),
    };
    let across = sign * (half + point.offset_m);
    let p = [
        frame.position.x + frame.side.x * across,
        frame.position.y + point.height_offset_m,
        frame.position.z + frame.side.z * across,
    ];
    Ok(json!({
        "at": laps.track_ref(&point.at)?,
        "offsetM": point.offset_m,
        "heightOffsetM": round(point.height_offset_m, POSITION_DIGITS),
        "p": vec3(p, POSITION_DIGITS),
    }))
}

#[cfg(test)]
mod tests;
