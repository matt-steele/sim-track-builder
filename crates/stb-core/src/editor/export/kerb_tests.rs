//! Unit tests for exporting kerbs from the editor (T-020).

use super::*;
use crate::editor::{Document, FileMeta};
use crate::kn5::read_kn5;
use crate::layout::Station;
use crate::pit::Side;
use crate::pit::test_support::{ids, stadium_spec};
use crate::track::{CentrelineSource, OvalSpec};

/// The stadium with its default kerbs.
fn editor() -> Editor {
    let mut editor = Editor::default();
    let doc = Document::from_track(stadium_spec(), ids(), FileMeta::default());
    editor.open(doc, 0).unwrap();
    editor.place_default_kerbs(1).unwrap();
    editor
}

/// A small export spec, so the tests stay quick.
fn spec() -> ExportSpec {
    let mut spec = ExportSpec::new("kerbs");
    spec.texture_side = 16;
    spec
}

/// The names of the `.kn5`'s kerb meshes.
fn kerb_names(built: &BuiltTrack) -> Vec<String> {
    let kn5 = built
        .files
        .files
        .iter()
        .find(|f| f.path == "kerbs.kn5")
        .unwrap();
    read_kn5(&kn5.bytes)
        .unwrap()
        .root
        .walk()
        .iter()
        .filter(|n| n.name.contains("KERB"))
        .map(|n| n.name.clone())
        .collect()
}

#[test]
fn default_kerbs_export_as_kerb_meshes() {
    // Four kerbs, none sharing a run: four meshes.
    let built = editor().build_export(&spec()).unwrap();
    assert_eq!(kerb_names(&built).len(), 4);
    assert!(
        built
            .files
            .files
            .iter()
            .any(|f| f.path.ends_with("surfaces.ini"))
    );
}

#[test]
fn a_track_without_kerbs_exports_none() {
    let mut ed = editor();
    assert!(ed.undo());
    let built = ed.build_export(&spec()).unwrap();
    assert!(kerb_names(&built).is_empty());
}

#[test]
fn a_kerb_that_does_not_fit_stops_the_export() {
    // An open layout's kerb that runs backwards.
    let mut spec_open = stadium_spec();
    spec_open.closed = false;
    let mut doc = Document::from_track(spec_open, ids(), FileMeta::default());
    doc.add_kerb(Side::Left, Station::new("e2", 0.5), Station::new("e1", 0.5))
        .unwrap();
    let mut ed = Editor::default();
    ed.open(doc, 0).unwrap();
    // Any lap will do: the kerb fails before the road is read further.
    let lap = OvalSpec::default().centreline().unwrap();
    let err = ed.export_kerbs(&lap);
    assert!(matches!(err, Err(ExportError::Kerb(_))));
}

#[test]
fn export_kerbs_are_none_without_kerbs_and_measured_from_the_start_line() {
    let mut ed = editor();
    let lap = ed.layout().centreline().unwrap();
    // Measured on the layout's own lap, they are the editor's kerbs.
    assert_eq!(ed.export_kerbs(&lap).unwrap(), ed.kerb_bands().unwrap());
    assert!(ed.undo());
    assert!(ed.export_kerbs(&lap).unwrap().is_empty());
}

#[test]
fn thinning_keeps_a_frame_at_every_kerb_bend() {
    let ed = editor();
    let lap = ed.layout().centreline().unwrap();
    let kerbs = ed.kerb_bands().unwrap();
    let thin = thin_with_kerbs(&lap, &kerbs);
    for side in [Side::Left, Side::Right] {
        for bend in kerbs.bends(side) {
            // Within a centimetre: a fine frame that close serves as well.
            let kept = thin
                .frames()
                .iter()
                .any(|f| (f.distance - bend).abs() < 0.01);
            assert!(kept, "no frame at {bend}");
        }
    }
    // Without kerbs it is the plain thinning.
    let plain = thin_with_kerbs(&lap, &KerbBands::default());
    assert_eq!(plain, lap.thinned(ThinSpec::DEFAULT));
}
