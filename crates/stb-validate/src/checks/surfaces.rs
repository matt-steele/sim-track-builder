//! `data/surfaces.ini` defines usable surfaces, and every collision mesh
//! (a mesh named `<physics id above 0><KEY>...`, such as `01ROAD1`) matches one of them.

use std::collections::BTreeSet;

use stb_core::kn5::NodeKind;

use self::naming::{MeshKey, extra_keys, mesh_key};
use super::parsed_kn5s;
use crate::check::{Check, Finding};
use crate::ini::{Ini, Section};
use crate::track::{SURFACES_INI, TrackFolder};

/// Prefix of a surface section's name.
const SECTION_PREFIX: &str = "SURFACE_";
/// Key naming the surface.
const KEY: &str = "KEY";
/// Grip key.
const FRICTION: &str = "FRICTION";
/// Highest believable friction (Mugello's run 0.6 to 0.99).
const MAX_FRICTION: f64 = 2.0;
/// Keys that must be 0 or 1 when present.
const FLAGS: [&str; 2] = ["IS_VALID_TRACK", "IS_PITLANE"];
/// Flag marking a surface as part of the track (not a cut).
const VALID_TRACK: &str = "IS_VALID_TRACK";
/// Surfaces AC defines itself, so a track may use them without a section. The AC track guide
/// lists ROAD, GRASS, KERB and SAND as defaults, WALL for walls and PIT for the pit lane (Mugello
/// uses `ROAD` and `WALL` meshes with no section). Unconfirmed for Formula Libre.
pub const BUILTIN_KEYS: [&str; 6] = ["ROAD", "GRASS", "KERB", "SAND", "WALL", "PIT"];
/// The built-in surface that counts as drivable track.
const BUILTIN_ROAD: &str = "ROAD";
/// Most mesh names quoted in one finding.
const MAX_QUOTED: usize = 5;

/// Checks surface definitions and collision mesh names.
pub struct Surfaces;

impl Check for Surfaces {
    fn id(&self) -> &'static str {
        "surfaces"
    }

    fn description(&self) -> &'static str {
        "surfaces.ini is well formed and every collision mesh is named after a surface key"
    }

    fn run(&self, track: &TrackFolder) -> Vec<Finding> {
        // Missing or unparsable surfaces.ini is reported by the structure and data-files checks.
        let Ok(ini) = track.surfaces() else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let defined = definitions(ini, &mut out);
        let names: Vec<(&str, &str)> = parsed_kn5s(track)
            .flat_map(|(file, kn5)| {
                kn5.root.walk().into_iter().filter_map(move |n| {
                    matches!(n.kind, NodeKind::Mesh(_)).then_some((file, n.name.as_str()))
                })
            })
            .collect();
        if !track.kn5s().is_empty() && track.kn5s().iter().all(|m| m.kn5.is_ok()) {
            collision(&names, &defined, &mut out);
        }
        out
    }
}

/// A surface defined in `surfaces.ini`.
struct Defined {
    /// Its key.
    key: String,
    /// Whether it counts as track (`IS_VALID_TRACK=1`, the default).
    valid: bool,
}

/// Checks each section and returns the surfaces it defines.
fn definitions(ini: &Ini, out: &mut Vec<Finding>) -> Vec<Defined> {
    let mut defined: Vec<Defined> = Vec::new();
    for section in &ini.sections {
        if !section.name.starts_with(SECTION_PREFIX) {
            out.push(Finding::warning(
                SURFACES_INI,
                format!("[{}] is not a {SECTION_PREFIX}n section", section.name),
            ));
            continue;
        }
        let Some(key) = section.get(KEY).filter(|k| !k.is_empty()) else {
            out.push(Finding::error(
                SURFACES_INI,
                format!("[{}] has no {KEY}", section.name),
            ));
            continue;
        };
        if defined.iter().any(|d| d.key == key) {
            out.push(Finding::error(
                SURFACES_INI,
                format!("{KEY}={key} is defined twice"),
            ));
        }
        fields(section, out);
        let valid = section.number(VALID_TRACK).is_none_or(|v| v != 0.0);
        defined.push(Defined {
            key: key.to_owned(),
            valid,
        });
    }
    defined
}

/// Checks a section's friction and flags.
fn fields(section: &Section, out: &mut Vec<Finding>) {
    let name = &section.name;
    if !section
        .number(FRICTION)
        .is_some_and(|f| f > 0.0 && f <= MAX_FRICTION)
    {
        out.push(Finding::error(
            SURFACES_INI,
            format!("[{name}] {FRICTION} must be a number above 0 and at most {MAX_FRICTION}"),
        ));
    }
    for flag in FLAGS {
        if let Some(value) = section.get(flag)
            && value != "0"
            && value != "1"
        {
            out.push(Finding::error(
                SURFACES_INI,
                format!("[{name}] {flag}={value} must be 0 or 1"),
            ));
        }
    }
}

/// What the collision meshes add up to.
#[derive(Default)]
struct Tally<'k> {
    /// `file:mesh` names that match no key.
    unknown: Vec<String>,
    /// `file:mesh (KEY, ...)` names that also mention other keys.
    mixed: Vec<String>,
    /// Built-in keys used with no section in `surfaces.ini`.
    builtin: BTreeSet<&'k str>,
    /// Collision meshes seen.
    count: usize,
    /// Whether any uses a surface that counts as track.
    drivable: bool,
}

/// Sorts every collision mesh by the surface it uses.
fn tally<'k>(names: &[(&str, &str)], defined: &'k [Defined]) -> Tally<'k> {
    let mut t = Tally::default();
    let mut keys: Vec<&str> = defined
        .iter()
        .map(|d| d.key.as_str())
        .chain(BUILTIN_KEYS)
        .collect();
    // A defined key may shadow a built-in one of the same name.
    keys.sort_unstable();
    keys.dedup();
    for &(file, name) in names {
        match mesh_key(name, &keys) {
            MeshKey::Visual => continue,
            MeshKey::Unknown => t.unknown.push(format!("{file}:{name}")),
            // A key defined here counts by its own flag; a built-in one only if it is ROAD.
            MeshKey::Key(key) => {
                let extra = extra_keys(name, key, &keys);
                if !extra.is_empty() {
                    t.mixed
                        .push(format!("{file}:{name} ({})", extra.join(", ")));
                }
                if let Some(d) = defined.iter().find(|d| d.key == key) {
                    t.drivable |= d.valid;
                } else {
                    t.builtin.insert(key);
                    t.drivable |= key == BUILTIN_ROAD;
                }
            }
        }
        t.count += 1;
    }
    t
}

/// Checks collision meshes match a surface, and that something drivable exists.
fn collision(names: &[(&str, &str)], defined: &[Defined], out: &mut Vec<Finding>) {
    let t = tally(names, defined);
    if !t.unknown.is_empty() {
        let (count, quoted) = (t.unknown.len(), quote(&t.unknown));
        out.push(Finding::error(
            SURFACES_INI,
            format!("{count} collision mesh(es) match no surface key: {quoted}"),
        ));
    }
    if !t.mixed.is_empty() {
        let (count, quoted) = (t.mixed.len(), quote(&t.mixed));
        out.push(Finding::warning(SURFACES_INI, format!("{count} collision mesh(es) name more than one surface key, so AC may pick the wrong one: {quoted}")));
    }
    if !t.builtin.is_empty() {
        let keys = t.builtin.into_iter().collect::<Vec<_>>().join(", ");
        out.push(Finding::warning(SURFACES_INI, format!("meshes use AC's built-in {keys} with no section here; Formula Libre may not define them")));
    }
    if t.count == 0 {
        out.push(Finding::error(
            SURFACES_INI,
            "no collision meshes (named <digits><KEY>): cars would fall through",
        ));
    } else if !t.drivable {
        out.push(Finding::error(
            SURFACES_INI,
            format!("no collision mesh uses a surface with {VALID_TRACK}=1"),
        ));
    }
}

/// The first few names, comma separated.
fn quote(names: &[String]) -> String {
    names
        .iter()
        .take(MAX_QUOTED)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ")
}

mod naming;
#[cfg(test)]
mod tests;
