//! Unit tests for the parent module.
use super::*;
use crate::kerb::{KerbProfile, KerbSpan, MAX_HEIGHT_M};
use crate::kn5::NodeKind;
use crate::track::{CentrelineSource, OvalSpec};

/// Most vertices per test mesh.
pub(super) const LIMIT: usize = 60_000;

/// The default oval.
pub(super) fn oval() -> Centreline {
    OvalSpec::default().centreline().unwrap()
}

/// One kerb on `side` from `start_s` for `length_m`, 1.2 m wide and 15 cm high.
pub(super) fn span(side: Side, start_s: f64, length_m: f64, profile: KerbProfile) -> KerbSpan {
    KerbSpan {
        side,
        start_s,
        length_m,
        width_m: 1.2,
        height_m: MAX_HEIGHT_M,
        shape: profile.shape(),
    }
}

/// Bands on `line`'s lap holding `spans`.
pub(super) fn bands(line: &Centreline, spans: Vec<KerbSpan>) -> KerbBands {
    KerbBands {
        spans,
        lap_m: line.length(),
        closed: true,
    }
}

/// The meshes of `nodes`.
pub(super) fn meshes(nodes: &[Node]) -> Vec<&Mesh> {
    nodes
        .iter()
        .filter_map(|n| match &n.kind {
            NodeKind::Mesh(m) => Some(m.as_ref()),
            NodeKind::Dummy { .. } => None,
        })
        .collect()
}

#[test]
fn outer_edges_step_out_by_the_kerb_where_there_is_one() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![span(Side::Left, 50.0, 40.0, KerbProfile::Rounded)],
    );
    let frame = line.sample_at(70.0);
    let (low, high) = outer_edges(&kerbs, &frame);
    assert_eq!(low, -frame.half_width_right);
    assert!((high - (frame.half_width_left + 1.2)).abs() < 1e-12);
    // Away from it, and with no kerbs, the road edges.
    let far = line.sample_at(300.0);
    assert_eq!(
        outer_edges(&kerbs, &far),
        (-far.half_width_right, far.half_width_left)
    );
    assert_eq!(
        outer_edges(&KerbBands::default(), &frame).1,
        frame.half_width_left
    );
}

#[test]
fn runs_cover_each_kerb_with_a_bare_row_either_side() {
    let line = oval();
    let kerbs = bands(
        &line,
        vec![span(Side::Right, 50.0, 40.0, KerbProfile::Flat)],
    );
    let found = runs(&line, &kerbs, Side::Right);
    assert_eq!(found.len(), 1);
    let (first, last) = found[0];
    let n = line.len();
    assert!(cross(&kerbs, Side::Right, line.wrapped(first)).is_none());
    assert!(cross(&kerbs, Side::Right, line.wrapped(first + 1)).is_some());
    assert!(cross(&kerbs, Side::Right, line.wrapped(last)).is_none());
    assert!(cross(&kerbs, Side::Right, line.wrapped(last - 1)).is_some());
    assert!(last < n);
    // Nothing on the other side.
    assert!(runs(&line, &kerbs, Side::Left).is_empty());
}

#[test]
fn a_kerb_through_the_start_line_is_one_run_and_one_right_round_is_the_lap() {
    let line = oval();
    let n = line.len();
    let lap = line.length();
    let through = bands(
        &line,
        vec![span(Side::Left, lap - 20.0, 40.0, KerbProfile::Rounded)],
    );
    let found = runs(&line, &through, Side::Left);
    assert_eq!(found.len(), 1);
    assert!(found[0].0 < n && found[0].1 > n);
    let all = bands(
        &line,
        vec![span(Side::Left, 0.0, lap, KerbProfile::Rounded)],
    );
    let mut wide = all.clone();
    // Starting half a row before the line and running two laps, every row has a kerb.
    wide.spans[0].start_s = -line.wrapped(1).distance / 2.0;
    wide.spans[0].length_m = lap * 2.0;
    assert_eq!(runs(&line, &wide, Side::Left), vec![(0, n)]);
}

#[test]
fn an_open_roads_runs_stop_at_its_ends() {
    // The same kerbs on an open road: one through the start splits in two, and
    // one along the whole road runs from the first row to the last.
    let line = oval();
    let n = line.len();
    let lap = line.length();
    let mut through = bands(
        &line,
        vec![span(Side::Left, lap - 20.0, 40.0, KerbProfile::Rounded)],
    );
    through.closed = false;
    let found = runs(&line, &through, Side::Left);
    assert!(found.iter().all(|&(first, last)| first < last && last < n));
    let mut wide = through.clone();
    wide.spans[0].start_s = -1.0;
    wide.spans[0].length_m = lap * 2.0;
    assert_eq!(runs(&line, &wide, Side::Left), vec![(0, n - 1)]);
}

#[test]
fn open_runs_include_the_bare_rows_inside_the_road() {
    assert_eq!(
        open_runs(&[false, true, true, false, true]),
        vec![(0, 3), (3, 4)]
    );
    assert_eq!(open_runs(&[true, false]), vec![(0, 1)]);
    assert!(open_runs(&[false, false]).is_empty());
}

#[test]
fn pieces_share_their_border_rows() {
    assert_eq!(pieces((0, 10), 4), vec![(0, 3), (3, 6), (6, 9), (9, 10)]);
    assert_eq!(pieces((5, 7), 100), vec![(5, 7)]);
    assert_eq!(pieces((0, 2), 1), vec![(0, 1), (1, 2)]);
}

#[test]
fn long_runs_split_under_the_vertex_limit() {
    let line = oval();
    let lap = line.length();
    let kerbs = bands(
        &line,
        vec![span(Side::Left, 0.0, lap * 0.9, KerbProfile::Flat)],
    );
    let mut counter = 0;
    let limit = 10 * (KERB_STRIPS + 1);
    let nodes = kerb_nodes(&line, &kerbs, 3, limit, &mut counter);
    assert!(nodes.len() > 1);
    assert!(meshes(&nodes).iter().all(|m| m.vertices.len() <= limit));
}

#[test]
fn kerb_meshes_are_the_named_nodes_meshes_left_then_right() {
    // The preview's unnamed meshes match the export's nodes one for one, in order.
    let line = oval();
    let kerbs = bands(
        &line,
        vec![
            span(Side::Right, 100.0, 30.0, KerbProfile::Rounded),
            span(Side::Left, 300.0, 30.0, KerbProfile::Ramp),
        ],
    );
    let plain = kerb_meshes(&line, &kerbs, 5, LIMIT);
    let mut counter = 0;
    let nodes = kerb_nodes(&line, &kerbs, 5, LIMIT, &mut counter);
    assert_eq!(plain.len(), 2);
    assert_eq!(meshes(&nodes), plain.iter().collect::<Vec<_>>());
    // Left first: its mesh lies on the high-lateral side, round s = 300.
    let first = line.sample_at(315.0);
    let p = plain[0].vertices[0].position;
    let near = (f64::from(p[0]) - first.position.x).hypot(f64::from(p[2]) - first.position.z);
    assert!(near < 30.0, "{near}");
    assert!(plain.iter().all(|m| m.material == 5));
}

#[test]
fn no_kerbs_make_no_meshes() {
    let line = oval();
    assert!(kerb_meshes(&line, &bands(&line, Vec::new()), 0, LIMIT).is_empty());
}

#[test]
fn an_edited_profile_adds_a_column_at_each_of_its_points() {
    // Two even strips' worth of columns plus one per profile point, deduplicated: a
    // point already on the even grid adds none.
    let line = oval();
    let mut custom = span(Side::Left, 100.0, 30.0, KerbProfile::Flat);
    let point = |t, rise| crate::kerb::ProfilePoint { t, rise };
    custom.shape = crate::kerb::KerbShape::new(&[point(0.1, 0.4), point(0.5, 1.0)]);
    let kerbs = bands(&line, vec![custom]);
    let mesh = &kerb_meshes(&line, &kerbs, 0, LIMIT)[0];
    // 7 even columns, plus 0.1 (0.5 is already one): 8 per row.
    assert_eq!(mesh.vertices.len() % (KERB_STRIPS + 2), 0);
    // The peak sits at its point's height, 15 cm, over the road's own level.
    let top = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MIN, f32::max);
    let low = mesh
        .vertices
        .iter()
        .map(|v| v.position[1])
        .fold(f32::MAX, f32::min);
    assert!((f64::from(top - low) - MAX_HEIGHT_M).abs() < 1e-3);
    // A right kerb mirrors the columns: still one per point.
    let mut right = span(Side::Right, 100.0, 30.0, KerbProfile::Flat);
    right.shape = crate::kerb::KerbShape::new(&[point(0.1, 0.4)]);
    let kerbs = bands(&line, vec![right]);
    let mesh = &kerb_meshes(&line, &kerbs, 0, LIMIT)[0];
    assert_eq!(mesh.vertices.len() % (KERB_STRIPS + 2), 0);
}

#[test]
fn a_kerb_with_its_own_colours_picks_its_texture_slot_and_band_length() {
    use crate::kerb::KerbColours;
    let line = oval();
    let own = KerbColours {
        colours: vec![[250, 220, 0], [10, 10, 10]],
        band_m: 0.5,
    };
    let mut yellow = span(Side::Left, 100.0, 30.0, KerbProfile::Flat);
    yellow.shape = yellow.shape.with_colours(Some(&own)).in_slot(1, 2);
    let kerbs = bands(&line, vec![yellow]);
    let mesh = &kerb_meshes(&line, &kerbs, 0, LIMIT)[0];
    // Slot 1 of 2 is the right half of the texture; V counts one repeat per metre
    // (two 0.5 m bands), so the kerb ends at about 130 (a bare row beyond its end adds a few).
    assert!(mesh.vertices.iter().all(|v| v.uv[0] > 0.5));
    let v = mesh
        .vertices
        .iter()
        .map(|v| v.uv[1])
        .fold(f32::MIN, f32::max);
    assert!((v - 130.0).abs() < 10.0 && v > 130.0, "{v}");
}
