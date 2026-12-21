//! `StbgFeedback`: the Formula Libre runtime's way into `stb_stbg::feedback::session`
//! (STBG-26). Like the other bridges this only converts types: vectors, byte arrays and
//! dictionaries in and out. The channels, decay and wind are engine-free in `stb-stbg`.

use godot::prelude::*;
use stb_stbg::feedback::channel::{RUBBER_ID, WEAR_ID};
use stb_stbg::feedback::session::FeedbackSession;
use stb_stbg::feedback::wind::WindConfig;
use stb_stbg::manifest::RoadSurface;

/// File name recorded in the road grid description; the bridge never reads it.
const GRID_FILE: &str = "physics/road.bin";

/// The rubber, wear and wind channels of one loaded track.
#[derive(GodotClass)]
#[class(base=RefCounted, no_init)]
pub struct StbgFeedback {
    session: FeedbackSession,
}

/// A dictionary number as f64, whether `GDScript` wrote it as an int or a float.
fn number_of(settings: &VarDictionary, key: &str) -> Option<f64> {
    let value = settings.get(key)?;
    value
        .try_to::<f64>()
        .ok()
        .or_else(|| value.try_to::<i64>().ok().map(|v| v as f64))
}

/// Reads the wind settings from a dictionary, keeping the default for any missing key.
fn wind_config(settings: &VarDictionary) -> WindConfig {
    let mut config = WindConfig::default();
    let number = |key: &str, fallback: f64| number_of(settings, key).unwrap_or(fallback);
    config.direction_deg = number("direction_deg", config.direction_deg);
    config.mean_speed_ms = number("mean_speed_ms", config.mean_speed_ms);
    config.gust_fraction = number("gust_fraction", config.gust_fraction);
    config.gust_period_s = number("gust_period_s", config.gust_period_s);
    config.seed = number("seed", config.seed as f64) as u64;
    config
}

/// Reads the road grid from a dictionary with the manifest's `road_surface` key names.
fn road_grid(grid: &VarDictionary) -> Option<RoadSurface> {
    let number = |key: &str| number_of(grid, key);
    Some(RoadSurface {
        file: GRID_FILE.into(),
        columns: number("columns")? as u32,
        rows: number("rows")? as u32,
        along_spacing_m: number("along_spacing_m")?,
        across_min_m: number("across_min_m")?,
        across_spacing_m: number("across_spacing_m")?,
    })
}

#[godot_api]
impl StbgFeedback {
    /// Channel id of the rubber layer (Godot constants are integers only, so this is a call).
    #[func]
    fn rubber_id() -> GString {
        GString::from(RUBBER_ID)
    }

    /// Channel id of the wear layer.
    #[func]
    fn wear_id() -> GString {
        GString::from(WEAR_ID)
    }

    /// A session over the road `grid` (`columns`, `rows`, `along_spacing_m`, `across_min_m`,
    /// `across_spacing_m`) on a lap `length_m` long, with `wind` settings (`direction_deg`,
    /// `mean_speed_ms`, `gust_fraction`, `gust_period_s`, `seed`; all optional). Returns null
    /// and logs the reason when the grid is unusable.
    #[func]
    fn create(
        grid: VarDictionary,
        closed: bool,
        length_m: f64,
        wind: VarDictionary,
    ) -> Option<Gd<Self>> {
        let Some(spec) = road_grid(&grid) else {
            godot_error!("StbgFeedback: the road grid is missing a key");
            return None;
        };
        match FeedbackSession::new(&spec, closed, length_m, wind_config(&wind)) {
            Ok(session) => Some(Gd::from_object(Self { session })),
            Err(reason) => {
                godot_error!("StbgFeedback: {reason}");
                None
            }
        }
    }

    /// Moves the session clock and every channel on by `dt_s` seconds.
    #[func]
    fn advance(&mut self, dt_s: f64) {
        self.session.advance(dt_s);
    }

    /// A tyre slid `slip_m` metres at (`s`, `t`) on a surface of manifest class `surface_class`.
    /// Returns false, changing nothing, for an unknown class.
    #[func]
    fn contact(&mut self, s: f64, t: f64, slip_m: f64, surface_class: GString) -> bool {
        let result = self
            .session
            .contact(s, t, slip_m as f32, &surface_class.to_string());
        result.is_ok()
    }

    /// How much dust (0 to 1) a tyre sliding `slip_m` metres on a surface of manifest class
    /// `surface_class` raises; 0 for an unknown class, which has nothing to raise.
    #[func]
    fn dust(&self, surface_class: GString, slip_m: f64) -> f64 {
        let raised = self
            .session
            .dust(&surface_class.to_string(), slip_m as f32)
            .unwrap_or(0.0);
        f64::from(raised)
    }

    /// The rubber or wear layer as `{columns, rows, r8: PackedByteArray}`; empty for another id.
    #[func]
    fn layer_texels(&self, id: GString) -> VarDictionary {
        let mut out = VarDictionary::new();
        if let Some(texels) = self.session.texels(&id.to_string()) {
            out.set("columns", i64::from(texels.columns));
            out.set("rows", i64::from(texels.rows));
            out.set("r8", &PackedByteArray::from(texels.r8.as_slice()));
        }
        out
    }

    /// Rubber or wear coverage (0 to 1) at (`s`, `t`).
    #[func]
    fn coverage(&self, id: GString, s: f64, t: f64) -> f64 {
        f64::from(self.session.coverage(&id.to_string(), s, t))
    }

    /// Wind velocity in metres per second at a world `position`, `height_agl_m` above ground.
    #[func]
    fn wind(&self, position: Vector3, height_agl_m: f64) -> Vector3 {
        let at = [
            f64::from(position.x),
            f64::from(position.y),
            f64::from(position.z),
        ];
        let v = self.session.wind(at, height_agl_m);
        Vector3::new(v[0] as f32, v[1] as f32, v[2] as f32)
    }
}
