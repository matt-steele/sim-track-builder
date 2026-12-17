//! Shared fixtures for the contract document's tests: one rich track built once, so
//! each test reads the same export instead of building its own.

use std::sync::OnceLock;

use crate::editor::{BuiltTrack, Editor, ExportDetail, open_file};
use crate::export::{ExportSpec, Intermediate, intermediate};

/// A circuit with a pit lane, kerbs, walls, areas, trees, sector lines, terrain points,
/// curves and an imported height grid.
const RICH: &str =
    include_str!("../../../../stb-validate/tests/fixtures/cholla-pit-circuit.stbtrack");
/// A point-to-point hill climb, the one open road.
const OPEN: &str =
    include_str!("../../../../stb-validate/tests/fixtures/hillclimb-point-to-point.stbtrack");
/// The track id the fixtures are exported as.
pub const TEST_ID: &str = "intermediate_test";

/// An export of a fixture with everything the contract reads.
pub struct Fixture {
    /// The editor the export was built from.
    pub editor: Editor,
    /// The built folder.
    pub built: BuiltTrack,
    /// The road and scene behind it.
    pub detail: ExportDetail,
    /// The contract document written from them.
    pub packet: Intermediate,
}

/// Opens `text` and builds its export and contract.
fn build(text: &str) -> Fixture {
    let mut editor = Editor::default();
    editor
        .open(open_file(text).expect("fixture reads"), 0)
        .expect("fixture opens");
    let (built, detail) = editor
        .build_export_detailed(&ExportSpec::new(TEST_ID))
        .expect("fixture exports");
    let packet = intermediate(&editor, &built, &detail).expect("contract builds");
    Fixture {
        editor,
        built,
        detail,
        packet,
    }
}

/// The rich circuit, built once.
pub fn rich() -> &'static Fixture {
    static BUILT: OnceLock<Fixture> = OnceLock::new();
    BUILT.get_or_init(|| build(RICH))
}

/// The open hill climb, built once.
pub fn open_road() -> &'static Fixture {
    static BUILT: OnceLock<Fixture> = OnceLock::new();
    BUILT.get_or_init(|| build(OPEN))
}
