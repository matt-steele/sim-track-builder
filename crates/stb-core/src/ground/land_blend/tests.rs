//! Unit tests for the parent module.
use super::*;

#[test]
fn the_defaults_are_the_lands_own() {
    let d = LandBlend::default();
    assert_eq!(d.land(LandSpec::default()), LandSpec::default());
    assert_eq!(d.conform(ConformSpec::default()), ConformSpec::default());
    assert!(d.check().is_ok());
}

#[test]
fn settings_reach_the_land_and_the_preview_alike() {
    let wide = LandBlend {
        width_m: MAX_FALLOFF_WIDTH_M,
        max_slope: 0.3,
        gap_fill_m: 80.0,
    };
    let land = wide.land(LandSpec::default());
    let preview = wide.conform(ConformSpec::default());
    assert_eq!(land.blend(), preview_blend(&preview));
    assert_eq!(land.blend_m, MAX_FALLOFF_WIDTH_M);
    assert!(land.max_blend_m >= land.blend_m);
    // Everything else is kept.
    assert_eq!(land.spacing_m, LandSpec::default().spacing_m);
    assert_eq!(preview.sink_m, ConformSpec::default().sink_m);
}

/// The preview's blend numbers in the land's terms.
fn preview_blend(c: &ConformSpec) -> crate::terrain::BlendSpec {
    crate::terrain::BlendSpec {
        shoulder_m: c.shoulder_m,
        blend_m: c.blend_m,
        max_blend_m: c.max_blend_m,
        max_slope: c.max_slope,
        gap_fill_m: c.gap_fill_m,
    }
}

#[test]
fn values_out_of_range_are_refused_by_name() {
    let d = LandBlend::default();
    let width = LandBlend { width_m: 1.0, ..d }.check().unwrap_err();
    assert!(width.contains("falloff width"));
    let slope = LandBlend {
        max_slope: f64::NAN,
        ..d
    }
    .check()
    .unwrap_err();
    assert!(slope.contains("steepest bank"));
    let gap = LandBlend {
        gap_fill_m: -1.0,
        ..d
    }
    .check()
    .unwrap_err();
    assert!(gap.contains("graded gap"));
    assert!(
        LandBlend {
            gap_fill_m: 0.0,
            ..d
        }
        .check()
        .is_ok()
    );
}

#[test]
fn it_saves_with_camel_case_names() {
    let json = serde_json::to_value(LandBlend::default()).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"widthM": 20.0, "maxSlope": 0.6, "gapFillM": 50.0})
    );
    let back: LandBlend = serde_json::from_value(json).unwrap();
    assert_eq!(back, LandBlend::default());
}
