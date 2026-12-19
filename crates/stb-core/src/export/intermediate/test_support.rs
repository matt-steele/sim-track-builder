//! Shared fixtures for the contract document's tests: one rich track built once, so
//! each test reads the same export instead of building its own.

use std::sync::OnceLock;

use crate::editor::{BuiltTrack, Editor, ExportDetail, open_file};
use crate::export::{ExportSpec, Intermediate, intermediate};
use crate::scenery::StructureKind;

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
    built_from(editor)
}

/// Builds the export and contract of `editor`.
fn built_from(editor: Editor) -> Fixture {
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

/// The rich circuit with a grandstand, a gantry and a braking board placed beside it, built once.
pub fn with_structures() -> &'static Fixture {
    static BUILT: OnceLock<Fixture> = OnceLock::new();
    BUILT.get_or_init(|| {
        let mut editor = Editor::default();
        editor
            .open(open_file(RICH).expect("fixture reads"), 0)
            .expect("fixture opens");
        // Beside the road: the first structure sits at the first sample, the second a
        // long way out on no ground.
        let at = editor.layout().samples[0].pose;
        editor
            .add_structure(StructureKind::Grandstand, (at.x + 40.0, -at.y + 40.0), 1)
            .expect("placed");
        editor
            .add_structure(StructureKind::Gantry, (40_000.0, 40_000.0), 2)
            .expect("placed");
        // A sign beside it, which only the decor list carries.
        editor
            .add_structure(StructureKind::BrakingBoard, (at.x + 70.0, -at.y + 70.0), 3)
            .expect("placed");
        built_from(editor)
    })
}

/// The open hill climb, built once.
pub fn open_road() -> &'static Fixture {
    static BUILT: OnceLock<Fixture> = OnceLock::new();
    BUILT.get_or_init(|| build(OPEN))
}

/// The rich circuit with a custom mesh and a hoarding showing a picture beside it, built once.
pub fn with_custom() -> &'static Fixture {
    use crate::scenery::custom::{CustomMaterial, CustomMesh, MeshPart};
    static BUILT: OnceLock<Fixture> = OnceLock::new();
    BUILT.get_or_init(|| {
        let mut editor = Editor::default();
        editor
            .open(open_file(RICH).expect("fixture reads"), 0)
            .expect("fixture opens");
        let at = editor.layout().samples[0].pose;
        // A wedge three metres high, two wide and one deep.
        let wedge = CustomMesh {
            name: "wedge.fbx".into(),
            positions: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 3.0, 1.0]],
            normals: vec![[0.0, 0.0, 1.0]; 3],
            uvs: vec![[0.0, 0.0]; 3],
            parts: vec![MeshPart {
                material: 0,
                indices: vec![0, 1, 2],
            }],
            materials: vec![CustomMaterial {
                name: "m".into(),
                colour: [0.5; 3],
                image: None,
            }],
            images: Vec::new(),
        };
        editor
            .add_custom_mesh(wedge, (at.x + 40.0, -at.y + 40.0), 1)
            .expect("placed");
        // And a hoarding showing a picture.
        let png = crate::texture::encode_png(
            &crate::texture::Image::new(2, 2, vec![150; 16]).expect("image"),
        )
        .expect("png");
        let sign = editor
            .add_structure(StructureKind::Hoarding, (at.x + 70.0, -at.y + 70.0), 2)
            .expect("placed");
        editor
            .set_sign_image(&sign, "logo.png", &png, 3)
            .expect("picture");
        built_from(editor)
    })
}
