//! Unit tests for exporting profiled roads (kept apart from `tests.rs` for its size limit).

use super::tests::stadium_editor;
use crate::export::ExportSpec;
use crate::kn5::{NodeKind, read_kn5};
use crate::layout::Station;

#[test]
fn a_crowned_and_cambered_track_exports_with_fine_road_columns() {
    // Crowned straights and cambered corners: the road gets columns no wider than
    // the limit, its edges sit below its centre on the straights, and it verifies.
    use crate::surface::ProfilePreset;
    let mut editor = stadium_editor();
    for (element, preset) in [
        ("e0", ProfilePreset::Crowned),
        ("e1", ProfilePreset::CamberLeft),
        ("e2", ProfilePreset::Crowned),
        ("e3", ProfilePreset::CamberLeft),
    ] {
        let id = editor
            .add_profile_slice(Station::new(element, 0.5), 0)
            .unwrap();
        editor.set_profile_preset(&id, preset, 0).unwrap();
    }
    let built = editor.build_export(&ExportSpec::new("stb_test")).unwrap();
    let kn5 = read_kn5(built.files.get("stb_test.kn5").unwrap()).unwrap();
    let road = kn5
        .root
        .walk()
        .into_iter()
        .find_map(|n| match &n.kind {
            NodeKind::Mesh(mesh) if n.name.contains("ROAD") => Some(mesh.clone()),
            _ => None,
        })
        .unwrap();
    // 10 m of road at 0.75 m columns: 14 strips, 15 vertices a row.
    let rows = road.vertices.len() / 15;
    assert_eq!(road.vertices.len(), rows * 15);
    // At the crowned slice both edges are 10 cm under the centre; in the cambered
    // corners the right edge is up to 20 cm above it.
    let drops: Vec<(f32, f32)> = road
        .vertices
        .chunks(15)
        .map(|row| {
            let centre = row[7].position[1];
            (centre - row[0].position[1], centre - row[14].position[1])
        })
        .collect();
    assert!(
        drops
            .iter()
            .any(|&(r, l)| (r - 0.1).abs() < 0.002 && (l - 0.1).abs() < 0.002)
    );
    let lowest = drops.iter().map(|d| d.0).fold(f32::MAX, f32::min);
    assert!((lowest + 0.2).abs() < 0.01, "{lowest}");
}
