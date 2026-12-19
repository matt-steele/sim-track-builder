//! The trees of every tree band on the current layout (T-043), for the export, the
//! map and the 3D preview. Each band scatters on its own (see `scenery::scatter`),
//! kept clear of the road and its kerbs, the pit lane, the drivable areas and the
//! walls as they stand now, so the trees follow every edit.

use super::state::Editor;
use crate::export::{ExportError, ExportSpec};
use crate::kerb::KerbBands;
use crate::pit::Side;
use crate::scenery::{
    BandWall, Keepout, MAX_TREES_PER_TRACK, ROAD_CLEAR_M, ScatterInput, Tree, TreeBand,
    WALL_CLEAR_M, scatter_band,
};
use crate::surface::{CurveError, RoadSurface};
use crate::wall::WallSpan;

/// Spacing of the road segments the keepout holds, metres: short enough that the
/// segments follow the tightest turn to within a few centimetres.
const ROAD_SEGMENT_M: f64 = 2.0;

/// One tree band's trees.
#[derive(Debug, Clone, PartialEq)]
pub struct BandTrees {
    /// The band's id.
    pub id: String,
    /// Its trees, in the order they were placed.
    pub trees: Vec<Tree>,
}

/// A plan point from a world point (x east, z south).
fn plan(p: crate::math::Vec3) -> (f64, f64) {
    (p.x, -p.z)
}

impl Editor {
    /// The trees of every band that fits the current layout, in band order, at most
    /// [`MAX_TREES_PER_TRACK`] in all. A band that does not fit is left out, as the
    /// map shows it "does not fit".
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub fn band_trees(&self) -> Result<Vec<BandTrees>, CurveError> {
        self.band_trees_within(MAX_TREES_PER_TRACK)
    }

    /// [`Editor::band_trees`] with at most `budget` trees in all. Bands take their trees
    /// in order, so an earlier band keeps its trees (and their ids) whatever later
    /// bands ask for; the band that runs the budget out keeps its first trees, and the
    /// bands after it are listed with none and are not scattered at all.
    fn band_trees_within(&self, budget: usize) -> Result<Vec<BandTrees>, CurveError> {
        if self.document().tree_bands().is_empty() {
            return Ok(Vec::new());
        }
        let surface = self.road_surface()?;
        let kerbs = self.fitting_kerb_bands();
        let keepout = self.tree_keepout(&kerbs)?;
        let walls = self.wall_spans();
        let (mut out, mut left) = (Vec::new(), budget);
        for (band, span) in self.tree_band_spans() {
            let Ok(span) = span else { continue };
            if left == 0 {
                out.push(BandTrees {
                    id: band.id.clone(),
                    trees: Vec::new(),
                });
                continue;
            }
            // The band's walls: those on its side that fit, by their far face.
            let side_walls: Vec<BandWall> = walls
                .iter()
                .filter(|(w, _)| w.side == band.side)
                .filter_map(|(w, s)| {
                    let far_m = w.widest_offset_m() + w.kind.thickness_m();
                    s.as_ref().ok().map(|span| BandWall { span: *span, far_m })
                })
                .collect();
            let mut trees = self.scatter_one(band, span, &keepout, &side_walls, &surface);
            trees.truncate(left);
            left -= trees.len();
            out.push(BandTrees {
                id: band.id.clone(),
                trees,
            });
        }
        Ok(out)
    }

    /// `spec` with every band's trees, to stand on the ground the scene builds.
    ///
    /// # Errors
    /// [`ExportError`] only for a layout too degenerate to hold distinct points.
    pub(super) fn with_trees(&self, mut spec: ExportSpec) -> Result<ExportSpec, ExportError> {
        spec.scene.trees = self
            .band_trees()?
            .into_iter()
            .flat_map(|b| b.trees)
            .collect();
        Ok(spec)
    }

    /// `band`'s trees over `span`, kept clear of `keepout` and `walls`, with base
    /// heights from `surface`'s road edge on the band's side.
    fn scatter_one(
        &self,
        band: &TreeBand,
        span: WallSpan,
        keepout: &Keepout,
        walls: &[BandWall],
        surface: &dyn RoadSurface,
    ) -> Vec<Tree> {
        let layout = self.layout();
        let edge_height = |s: f64| {
            let half = layout.track_at(s).half_width;
            surface.height(s, band.side.sign() * half, half, half)
        };
        let input = ScatterInput {
            layout,
            keepout,
            walls,
            edge_height: &edge_height,
        };
        scatter_band(band, span, &input)
    }

    /// Everything trees keep clear of on the current layout: the road past its
    /// `kerbs`, the pit lane, the drivable areas and the walls.
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub(super) fn tree_keepout(&self, kerbs: &KerbBands) -> Result<Keepout, CurveError> {
        let mut keepout = self.ground_keepout(kerbs, true)?;
        // Step 5: the decor items (T-274): trees keep clear of every footprint.
        for item in self.document().structures() {
            keepout.add_ring(item.footprint().iter().map(|&(x, z)| (x, -z)).collect());
        }
        Ok(keepout)
    }

    /// The road past its `kerbs`, the pit lane and the walls, plus the drivable areas when
    /// `areas` is set (run-off is ground, not keep-out, for braking boards).
    ///
    /// # Errors
    /// [`CurveError`] only for a layout too degenerate to hold distinct points.
    pub(super) fn ground_keepout(
        &self,
        kerbs: &KerbBands,
        areas: bool,
    ) -> Result<Keepout, CurveError> {
        let layout = self.layout();
        let mut keepout = Keepout::new(layout.length_m, layout.closed);
        // Step 1: the road in short segments, as wide as its wider kerbed side.
        let stride = (ROAD_SEGMENT_M / layout.sample_step_m()).ceil().max(1.0) as usize;
        let mut picked: Vec<_> = layout.samples.iter().step_by(stride).collect();
        if let Some(last) = layout.samples.last() {
            picked.push(last);
        }
        for pair in picked.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let kerb = |s| {
                kerbs
                    .width_at(Side::Left, s)
                    .max(kerbs.width_at(Side::Right, s))
            };
            let reach = a.half_width.max(b.half_width) + kerb(a.s).max(kerb(b.s));
            let ends = ((a.pose.x, a.pose.y), (b.pose.x, b.pose.y));
            keepout.add_road(ends.0, ends.1, a.s, reach + ROAD_CLEAR_M);
        }
        // Step 2: the pit lane, if it builds.
        if let Some(pit) = self.pit_scene() {
            for pair in pit.lane.frames().windows(2) {
                let half = pair[0].half_width_left.max(pair[0].half_width_right);
                let (a, b) = (plan(pair[0].position), plan(pair[1].position));
                keepout.add_segment(a, b, half + ROAD_CLEAR_M);
            }
        }
        // Step 3: the drivable areas that build, whole.
        let outlines = if areas {
            self.runoff_outlines()?
        } else {
            Vec::new()
        };
        for outline in outlines.into_iter().flatten() {
            keepout.add_ring(outline.ring().iter().map(|v| (v.x, v.y)).collect());
        }
        // Step 4: the walls, along the middle of their footprint.
        for wall in self.wall_builds()? {
            let radius = wall.kind.thickness_m() / 2.0 + WALL_CLEAR_M;
            let mids: Vec<_> = wall
                .sections
                .iter()
                .map(|s| plan((s.near + s.far) * 0.5))
                .collect();
            for pair in mids.windows(2) {
                keepout.add_segment(pair[0], pair[1], radius);
            }
        }
        Ok(keepout)
    }
}

#[cfg(test)]
mod tests;
