//! Unit tests for the parent module. The models are small ASCII FBX files written here.
use super::*;

/// What to put in a test model.
struct Model {
    /// The file's `UnitScaleFactor`: centimetres per unit.
    unit_cm: f64,
    /// The file's `UpAxis`: 1 for Y, 2 for Z.
    up_axis: i32,
    /// Edge lengths along the file's x, y and z.
    size: [f64; 3],
    /// A texture file name to give the material, if any.
    texture: Option<&'static str>,
}

impl Default for Model {
    /// A one-metre cube in a Y-up file measured in metres.
    fn default() -> Self {
        Self {
            unit_cm: 100.0,
            up_axis: 1,
            size: [1.0; 3],
            texture: None,
        }
    }
}

/// The corners of the cube, as FBX's flat vertex list.
fn vertices(size: [f64; 3]) -> String {
    let corners = [
        (0, 0, 0),
        (1, 0, 0),
        (1, 1, 0),
        (0, 1, 0),
        (0, 0, 1),
        (1, 0, 1),
        (1, 1, 1),
        (0, 1, 1),
    ];
    let numbers: Vec<String> = corners
        .iter()
        .flat_map(|&(x, y, z)| {
            [x, y, z]
                .into_iter()
                .zip(size)
                .map(|(c, s)| (f64::from(c) * s).to_string())
        })
        .collect();
    numbers.join(",")
}

/// The six quads of the cube, the last corner of each marked as FBX does.
const QUADS: &str = "0,3,2,-2, 4,5,6,-8, 0,1,5,-5, 1,2,6,-6, 2,3,7,-7, 3,0,4,-8";

impl Model {
    /// The model as ASCII FBX text.
    #[allow(clippy::format_push_string)]
    fn ascii(&self) -> String {
        let axis_props = format!(
            "P: \"UpAxis\", \"int\", \"Integer\", \"\",{}\n\
             P: \"UpAxisSign\", \"int\", \"Integer\", \"\",1\n\
             P: \"FrontAxis\", \"int\", \"Integer\", \"\",{}\n\
             P: \"FrontAxisSign\", \"int\", \"Integer\", \"\",1\n\
             P: \"CoordAxis\", \"int\", \"Integer\", \"\",0\n\
             P: \"CoordAxisSign\", \"int\", \"Integer\", \"\",1\n\
             P: \"UnitScaleFactor\", \"double\", \"Number\", \"\",{}\n",
            self.up_axis,
            if self.up_axis == 1 { 2 } else { 1 },
            self.unit_cm
        );
        let mut text = format!(
            "; FBX 7.3.0 project file\nFBXHeaderExtension:  {{\n FBXHeaderVersion: 1003\n FBXVersion: 7300\n}}\n\
             GlobalSettings:  {{\n Version: 1000\n Properties70:  {{\n{axis_props} }}\n}}\n\
             Objects:  {{\n\
              Geometry: 1000, \"Geometry::Cube\", \"Mesh\" {{\n\
               Vertices: *24 {{\n a: {} \n}}\n\
               PolygonVertexIndex: *24 {{\n a: {QUADS} \n}}\n\
               GeometryVersion: 124\n\
               LayerElementMaterial: 0 {{\n Version: 101\n Name: \"\"\n\
                MappingInformationType: \"AllSame\"\n ReferenceInformationType: \"IndexToDirect\"\n\
                Materials: *1 {{\n a: 0 \n}}\n }}\n\
               Layer: 0 {{\n Version: 100\n LayerElement:  {{\n Type: \"LayerElementMaterial\"\n TypedIndex: 0\n }}\n }}\n\
              }}\n\
              Model: 2000, \"Model::Cube\", \"Mesh\" {{\n Version: 232\n Properties70:  {{\n }}\n }}\n\
              Material: 3000, \"Material::Red\", \"\" {{\n Version: 102\n ShadingModel: \"phong\"\n\
               Properties70:  {{\n P: \"DiffuseColor\", \"Color\", \"\", \"A\",1,0.5,0.25\n }}\n }}\n",
            vertices(self.size)
        );
        if let Some(file) = self.texture {
            text.push_str(&format!(
                " Texture: 4000, \"Texture::t\", \"\" {{\n Type: \"TextureVideoClip\"\n\
                  FileName: \"C:\\art\\{file}\"\n RelativeFilename: \"..\\art\\{file}\"\n }}\n"
            ));
        }
        text +=
            "}\nConnections:  {\n C: \"OO\",2000,0\n C: \"OO\",1000,2000\n C: \"OO\",3000,2000\n";
        if self.texture.is_some() {
            text += " C: \"OP\",4000,3000, \"DiffuseColor\"\n";
        }
        text + "}\n"
    }
}

/// No sibling files at all.
fn nowhere(_: &str) -> Option<Vec<u8>> {
    None
}

/// Loads `model` with no sibling files.
fn load(model: &Model) -> Result<Imported, LoadError> {
    FbxLoader.load("cube.fbx", model.ascii().as_bytes(), &nowhere)
}

#[test]
fn it_reads_fbx_only() {
    assert_eq!(FbxLoader.extensions(), ["fbx"]);
}

#[test]
fn a_cube_loads_as_twelve_triangles_of_one_part() {
    let got = load(&Model::default()).unwrap();
    assert_eq!(got.mesh.name, "cube.fbx");
    assert_eq!(got.report.triangles, 12);
    assert_eq!(got.mesh.parts.len(), 1);
    assert_eq!(got.mesh.materials[0].name, "Red");
    assert_eq!(got.mesh.materials[0].colour, [1.0, 0.5, 0.25]);
    assert_eq!(got.mesh.check(), Ok(()));
    assert!(got.report.warnings.is_empty());
}

#[test]
fn units_are_converted_to_metres() {
    // A 200 unit cube in a file measured in centimetres is two metres across.
    let model = Model {
        unit_cm: 1.0,
        size: [200.0; 3],
        ..Model::default()
    };
    let got = load(&model).unwrap();
    for side in got.mesh.bounds().unwrap().size() {
        assert!((side - 2.0).abs() < 1e-4, "{side}");
    }
    assert!((got.report.source_unit_m - 0.01).abs() < 1e-9);
}

#[test]
fn a_z_up_file_is_turned_to_y_up() {
    // Two wide, four deep and one high in the file: the height must end up on y.
    let model = Model {
        up_axis: 2,
        size: [2.0, 4.0, 1.0],
        ..Model::default()
    };
    let got = load(&model).unwrap();
    let [x, y, z] = got.mesh.bounds().unwrap().size();
    assert!((x - 2.0).abs() < 1e-4 && (y - 1.0).abs() < 1e-4 && (z - 4.0).abs() < 1e-4);
}

#[test]
fn normals_are_unit_length_and_uvs_exist() {
    let got = load(&Model::default()).unwrap();
    for n in &got.mesh.normals {
        let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        assert!((length - 1.0).abs() < 1e-4);
    }
    assert_eq!(got.mesh.uvs.len(), got.mesh.positions.len());
}

#[test]
fn a_tiny_model_warns_about_units() {
    let model = Model {
        size: [0.001; 3],
        ..Model::default()
    };
    let got = load(&model).unwrap();
    assert!(got.report.warnings[0].contains("units may be wrong"));
}

#[test]
fn a_missing_texture_is_a_warning_and_the_colour_stays() {
    let model = Model {
        texture: Some("red.png"),
        ..Model::default()
    };
    let got = load(&model).unwrap();
    assert!(got.mesh.images.is_empty());
    assert_eq!(got.mesh.materials[0].image, None);
    assert!(got.report.warnings[0].contains("red.png"));
}

#[test]
fn a_texture_beside_the_file_is_kept_as_png() {
    let model = Model {
        texture: Some("red.png"),
        ..Model::default()
    };
    let png = crate::scenery::custom::fbx::image::tests::sample_png();
    let beside = |name: &str| (name == "red.png").then(|| png.clone());
    let got = FbxLoader
        .load("cube.fbx", model.ascii().as_bytes(), &beside)
        .unwrap();
    assert_eq!(got.mesh.images.len(), 1);
    assert_eq!(got.mesh.images[0].name, "red.png");
    assert_eq!(got.mesh.materials[0].image, Some(0));
    assert!(got.report.warnings.is_empty());
}

#[test]
fn garbage_and_empty_models_and_huge_files_are_refused() {
    let unreadable = FbxLoader.load("x.fbx", b"not an fbx file at all", &nowhere);
    assert!(matches!(unreadable, Err(LoadError::Unreadable(_))));
    let no_mesh = "; FBX 7.3.0 project file\nObjects:  {\n}\nConnections:  {\n}\n";
    assert_eq!(
        FbxLoader.load("x.fbx", no_mesh.as_bytes(), &nowhere),
        Err(LoadError::Empty)
    );
    let huge = vec![0_u8; MAX_MESH_FILE_BYTES + 1];
    assert_eq!(
        FbxLoader.load("x.fbx", &huge, &nowhere),
        Err(LoadError::TooLarge)
    );
}

#[test]
fn faces_with_no_material_get_a_grey_default() {
    let text = Model::default()
        .ascii()
        .replace(" C: \"OO\",3000,2000\n", "");
    let got = FbxLoader.load("c.fbx", text.as_bytes(), &nowhere).unwrap();
    assert_eq!(got.mesh.materials.len(), 1);
    assert_eq!(got.mesh.materials[0].name, "default");
}

#[test]
fn normalised_scales_to_length_one_or_points_up() {
    let n = normalised(Vec3 {
        x: 0.0,
        y: 0.0,
        z: 5.0,
    });
    assert_eq!(n, [0.0, 0.0, 1.0]);
    let zero = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    assert_eq!(normalised(zero), [0.0, 1.0, 0.0]);
}

#[test]
fn equal_vertices_share_a_key_and_different_ones_do_not() {
    let a = bit_key([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], [0.5, 0.5]);
    assert_eq!(a, bit_key([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], [0.5, 0.5]));
    assert_ne!(a, bit_key([1.0, 2.0, 3.0], [0.0, 1.0, 0.0], [0.5, 0.6]));
}
