//! Checks a scene spec before anything is built: names, counts, sizes, the grass
//! against the tightest turn, and a straight stretch for the grid and pit boxes.

use super::build::{GRID_MAX_BEND_DEG, STRAIGHT_TOLERANCE_RAD, SceneError, SceneSpec};
use super::markers::{MAX_SLOTS, marker_extent};
use super::material::SceneAssets;
use crate::naming::TRACK_ID;
use crate::track::Centreline;

/// How much the road turns in all, radians, from lap distance `from` to `to`: every
/// turn counted whichever way it goes, so a left and a right kink add up rather than
/// cancel (as they would in the heading's stray from the start).
#[must_use]
pub fn total_turning(line: &Centreline, from: f64, to: f64) -> f64 {
    // The headings in order: at `from`, at each sample inside the stretch, and at `to`.
    let (length, span) = (line.length(), to - from);
    let frames = line.frames();
    let first = frames.partition_point(|f| f.distance < from.rem_euclid(length));
    let inside = (0..frames.len())
        .map(|k| &frames[(first + k) % frames.len()])
        .take_while(|f| (f.distance - from).rem_euclid(length) <= span)
        .map(crate::track::Frame::heading);
    let headings: Vec<_> = std::iter::once(line.sample_at(from).heading())
        .chain(inside)
        .chain([line.sample_at(to).heading()])
        .collect();
    // Add up the angle between each heading and the next.
    headings
        .windows(2)
        .map(|pair| pair[0].dot(pair[1]).clamp(-1.0, 1.0).acos())
        .sum()
}

/// Whether `name` is non-empty and made only of letters, digits, `-`, `_` and `.`.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
}

/// Checks the sizes, counts and names in a spec and its textures, and that
/// the road is straight where the grid and pit boxes go.
/// Areas need their own textures, each with a plain name of its own.
fn check_area_textures(spec: &SceneSpec, assets: &SceneAssets) -> Result<(), SceneError> {
    if spec.ground.is_none() {
        return Ok(());
    }
    let areas = assets
        .areas
        .as_ref()
        .ok_or(SceneError::BadName("area textures"))?;
    let names = [
        &assets.road,
        &assets.grass,
        &areas.runoff,
        &areas.gravel,
        &areas.sand,
    ]
    .map(|t| t.name.as_str());
    let unique = names
        .iter()
        .enumerate()
        .all(|(i, n)| !names[..i].contains(n));
    if unique && names.iter().all(|n| is_plain_name(n)) {
        Ok(())
    } else {
        Err(SceneError::BadName("area texture names"))
    }
}

/// Kerbs need their own texture, with a plain name no other texture has.
fn check_kerb_texture(spec: &SceneSpec, assets: &SceneAssets) -> Result<(), SceneError> {
    if spec.kerbs.is_empty() {
        return Ok(());
    }
    let kerb = assets
        .kerb
        .as_ref()
        .ok_or(SceneError::BadName("kerb texture"))?;
    let mut others = vec![&assets.road, &assets.grass];
    if let Some(areas) = &assets.areas {
        others.extend([&areas.runoff, &areas.gravel, &areas.sand]);
    }
    if is_plain_name(&kerb.name) && others.iter().all(|t| t.name != kerb.name) {
        Ok(())
    } else {
        Err(SceneError::BadName("kerb texture name"))
    }
}

pub(super) fn validate(
    line: &Centreline,
    spec: &SceneSpec,
    assets: &SceneAssets,
) -> Result<(), SceneError> {
    // The track name is the folder and `.kn5` name, so it follows AC's id rule (T-069).
    TRACK_ID.check(&spec.name).map_err(SceneError::BadTrackId)?;
    // Texture names become file names in the `.kn5`, and samplers find textures by name.
    for (what, name) in [
        ("road texture name", assets.road.name.as_str()),
        ("grass texture name", assets.grass.name.as_str()),
    ] {
        if !is_plain_name(name) {
            return Err(SceneError::BadName(what));
        }
    }
    if assets.road.name == assets.grass.name {
        return Err(SceneError::BadName("texture names"));
    }
    check_area_textures(spec, assets)?;
    check_kerb_texture(spec, assets)?;
    for (what, n) in [
        ("grid slots", spec.grid_slots),
        ("pit boxes", spec.box_count()),
    ] {
        if !(1..=MAX_SLOTS).contains(&n) {
            return Err(SceneError::BadSlots(what));
        }
    }
    for (what, v) in [
        ("grass width", spec.grass_width_m),
        ("texture length along the track", spec.uv_along_tile_m),
        ("grass tile size", spec.grass_tile_m),
    ] {
        if !(v.is_finite() && v > 0.0) {
            return Err(SceneError::BadSize(what));
        }
    }
    // The inner grass band must not reach past the centre of the tightest turn, or it folds over.
    let widest_half = line
        .frames()
        .iter()
        .map(|f| f.half_width_left.max(f.half_width_right))
        .fold(0.0, f64::max);
    if widest_half + spec.grass_width_m >= line.min_turn_radius() {
        return Err(SceneError::GrassTooWide);
    }
    spec.grid.check().map_err(SceneError::BadGrid)?;
    // The grid and pits are placed by distance along the road, so that stretch must be
    // straight or bend only gently: the road may turn GRID_MAX_BEND_DEG in all (T-156),
    // counting every turn either way, with the straight tolerance on top for sampling noise.
    let (behind, ahead) = marker_extent(spec.road_markers(), &spec.grid);
    check_open_ends(line, spec)?;
    check_grid_bend(line, spec.start_m(), behind, ahead)
}

/// Checks that an open road (T-071) has a start and finish, and a circuit has neither.
fn check_open_ends(line: &Centreline, spec: &SceneSpec) -> Result<(), SceneError> {
    if line.is_open() == spec.ends.is_some() {
        Ok(())
    } else {
        Err(SceneError::OpenMismatch)
    }
}

/// Checks that the road from `behind` metres before the start line (`origin_m` along
/// `line`) to `ahead` metres past it turns at most [`GRID_MAX_BEND_DEG`] in all (plus the straight tolerance for noise).
///
/// # Errors
/// [`SceneError::NotStraight`], holding the stretch's length, when it turns more.
pub(super) fn check_grid_bend(
    line: &Centreline,
    origin_m: f64,
    behind: f64,
    ahead: f64,
) -> Result<(), SceneError> {
    let most = GRID_MAX_BEND_DEG.to_radians() + STRAIGHT_TOLERANCE_RAD;
    if total_turning(line, origin_m - behind, origin_m + ahead) > most {
        return Err(SceneError::NotStraight(behind + ahead));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
