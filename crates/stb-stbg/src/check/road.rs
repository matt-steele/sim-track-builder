//! Road surface rules (STBG-18): the grid is sane, covers the lap and the racing line, and
//! its file agrees with the manifest (header, size, finite heights, known surface ids).

use crate::files::PackageFiles;
use crate::finding::Finding;
use crate::manifest::{Manifest, RoadSurface};
use crate::road_surface::build::expected_columns;
use crate::road_surface::{MAX_CELLS, NO_SURFACE, RoadGrid, expected_len};

/// Checks the manifest entry and, when the file is there, the file against it.
#[must_use]
pub fn check(manifest: &Manifest, files: &dyn PackageFiles) -> Vec<Finding> {
    // Manifest-only rules first; the file is read only when they leave the grid usable.
    let Some(road) = &manifest.road_surface else {
        return Vec::new();
    };
    let mut findings = grid_problems(manifest, road);
    if findings.is_empty() {
        findings.extend(file_problems(manifest, road, files));
    }
    findings
}

/// Problems with the grid description itself.
fn grid_problems(manifest: &Manifest, road: &RoadSurface) -> Vec<Finding> {
    // Spacings first: the other rules divide by them.
    if road.along_spacing_m <= 0.0 || road.across_spacing_m <= 0.0 || manifest.track.length_m <= 0.0
    {
        return vec![Finding::error(
            "road_surface",
            "along_spacing_m, across_spacing_m and track.length_m must be positive",
        )];
    }
    let mut findings = Vec::new();
    let columns = expected_columns(
        manifest.track.length_m,
        road.along_spacing_m,
        manifest.track.closed,
    );
    if road.columns != columns {
        findings.push(Finding::error(
            "road_surface.columns",
            format!("is {}, expected {columns} to cover the lap", road.columns),
        ));
    }
    if road.rows < 2 || road.across_max_m() < road.across_min_m {
        findings.push(Finding::error("road_surface.rows", "needs at least 2 rows"));
    } else if road.across_min_m > 0.0 || road.across_max_m() < 0.0 {
        findings.push(Finding::error(
            "road_surface.across_min_m",
            "the grid must cover the racing line (t = 0)",
        ));
    }
    if road.cells() > MAX_CELLS {
        findings.push(Finding::error(
            "road_surface",
            format!("{} cells is over the {MAX_CELLS} limit", road.cells()),
        ));
    }
    if manifest.surfaces.len() >= usize::from(NO_SURFACE) {
        findings.push(Finding::error(
            "surfaces",
            format!(
                "at most {} surfaces when a road surface grid is used",
                NO_SURFACE - 1
            ),
        ));
    }
    findings
}

/// Problems with the grid file; a missing file is left to the reference check.
fn file_problems(
    manifest: &Manifest,
    road: &RoadSurface,
    files: &dyn PackageFiles,
) -> Vec<Finding> {
    let at = "road_surface.file";
    let want = expected_len(road.columns, road.rows);
    match files.len(&road.file) {
        None => return Vec::new(),
        Some(len) if len != want => {
            return vec![Finding::error(
                at,
                format!(
                    "is {len} bytes, expected {want} for {} x {} cells",
                    road.columns, road.rows
                ),
            )];
        }
        Some(_) => {}
    }
    // The size matches the manifest, so reading `want` bytes reads the whole file.
    let grid = match files.read_prefix(&road.file, want as usize) {
        Ok(bytes) => RoadGrid::decode(&bytes),
        Err(e) => Err(format!("cannot be read: {e}")),
    };
    match grid {
        Err(why) => vec![Finding::error(at, why)],
        Ok(grid) if (grid.columns, grid.rows) != (road.columns, road.rows) => vec![Finding::error(
            at,
            format!(
                "holds {} x {} cells, the manifest says {} x {}",
                grid.columns, grid.rows, road.columns, road.rows
            ),
        )],
        Ok(grid) => surface_problem(&grid, manifest.surfaces.len())
            .into_iter()
            .collect(),
    }
}

/// The first cell whose surface id names no manifest surface.
fn surface_problem(grid: &RoadGrid, known: usize) -> Option<Finding> {
    let at = grid
        .surfaces
        .iter()
        .position(|&id| id != NO_SURFACE && usize::from(id) >= known)?;
    Some(Finding::error(
        "road_surface.file",
        format!(
            "cell {at} has surface id {}, but the manifest lists {known} surfaces",
            grid.surfaces[at]
        ),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{example, example_files, example_with_road};

    #[test]
    fn check_passes_a_valid_grid_and_ignores_a_package_without_one() {
        let (manifest, files) = example_with_road();
        assert!(check(&manifest, &files).is_empty());
        assert!(check(&example(), &example_files()).is_empty());
    }

    #[test]
    fn check_names_each_grid_problem() {
        let (mut manifest, files) = example_with_road();
        let road = manifest.road_surface.as_mut().expect("road");
        road.columns = 9;
        road.across_min_m = 2.0;
        let at: Vec<String> = check(&manifest, &files).into_iter().map(|f| f.at).collect();
        assert_eq!(at, ["road_surface.columns", "road_surface.across_min_m"]);

        let (mut manifest, files) = example_with_road();
        let road = manifest.road_surface.as_mut().expect("road");
        road.along_spacing_m = 0.0;
        assert_eq!(check(&manifest, &files)[0].at, "road_surface");

        let (mut manifest, files) = example_with_road();
        manifest.track.length_m = 0.0;
        assert_eq!(check(&manifest, &files)[0].at, "road_surface");

        let (mut manifest, files) = example_with_road();
        manifest.road_surface.as_mut().expect("road").rows = 1;
        assert_eq!(check(&manifest, &files)[0].at, "road_surface.rows");

        let (mut manifest, files) = example_with_road();
        let road = manifest.road_surface.as_mut().expect("road");
        road.rows = 5_000_000;
        road.columns = 4;
        assert!(
            check(&manifest, &files)
                .iter()
                .any(|f| f.message.contains("limit"))
        );

        let (mut manifest, files) = example_with_road();
        manifest.surfaces = (0..255).map(|_| manifest.surfaces[0].clone()).collect();
        assert_eq!(check(&manifest, &files)[0].at, "surfaces");
    }

    #[test]
    fn check_names_each_file_problem() {
        let (manifest, mut files) = example_with_road();
        let path = manifest.road_surface.as_ref().expect("road").file.clone();
        let good = files.files[&path].clone();

        files
            .files
            .insert(path.clone(), good[..good.len() - 1].to_vec());
        assert!(check(&manifest, &files)[0].message.contains("expected"));

        let mut bad = good.clone();
        bad[0] = b'X';
        files.files.insert(path.clone(), bad);
        assert!(check(&manifest, &files)[0].message.contains("STBR"));

        let mut bad = good.clone();
        bad[8..12].copy_from_slice(&3_u32.to_le_bytes());
        bad[12..16].copy_from_slice(&4_u32.to_le_bytes());
        files.files.insert(path.clone(), bad);
        assert!(
            check(&manifest, &files)[0]
                .message
                .contains("manifest says")
        );

        let mut bad = good;
        let last = bad.len() - 1;
        bad[last] = 7;
        files.files.insert(path.clone(), bad);
        assert!(check(&manifest, &files)[0].message.contains("surface id 7"));

        files.files.remove(&path);
        assert!(check(&manifest, &files).is_empty());
    }
}
