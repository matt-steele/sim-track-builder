//! What a mesh name says about its surface: `<physics id><KEY><anything>`, such as `01ROAD1`.

/// What a mesh name says about its surface.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum MeshKey<'k> {
    /// No physics ID, or ID 0: a visual mesh, not a collision mesh.
    Visual,
    /// A collision mesh whose name matches no known key.
    Unknown,
    /// A collision mesh using this key.
    Key(&'k str),
}

/// The text after a mesh name's leading digits, or `None` when the physics ID is missing or 0
/// (the AC track guide: only an ID above 0 makes a mesh physical).
fn after_id(name: &str) -> Option<&str> {
    let rest = name.trim_start_matches(|c: char| c.is_ascii_digit());
    let id = &name[..name.len() - rest.len()];
    if id.bytes().all(|b| b == b'0') {
        return None;
    }
    Some(rest)
}

/// The surface key a mesh name uses: the longest key its name starts with after the physics ID.
pub(super) fn mesh_key<'k>(name: &str, keys: &[&'k str]) -> MeshKey<'k> {
    let Some(rest) = after_id(name) else {
        return MeshKey::Visual;
    };
    keys.iter()
        .copied()
        .filter(|k| rest.starts_with(k))
        .max_by_key(|k| k.len())
        .map_or(MeshKey::Unknown, MeshKey::Key)
}

/// Other surface keys a collision mesh's name mentions after its own key, in any case, such as
/// `ROAD` in `1GRASS_road`. The AC track guide says AC then picks a surface unpredictably.
pub(super) fn extra_keys<'k>(name: &str, key: &str, keys: &[&'k str]) -> Vec<&'k str> {
    let Some(tail) = after_id(name).and_then(|rest| rest.get(key.len()..)) else {
        return Vec::new();
    };
    let tail = tail.to_ascii_uppercase();
    keys.iter()
        .copied()
        .filter(|k| *k != key && tail.contains(&k.to_ascii_uppercase()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Keys used by the tests below.
    const KEYS: [&str; 4] = ["GRS", "GRS-CUT", "ROAD", "GRASS"];

    #[test]
    fn keys_match_the_longest_prefix() {
        // GRS-CUT-B uses GRS-CUT; a name without digits is not a collision mesh.
        assert_eq!(mesh_key("1GRS-CUT-B", &KEYS), MeshKey::Key("GRS-CUT"));
        assert_eq!(mesh_key("01ROAD1", &KEYS), MeshKey::Key("ROAD"));
        assert_eq!(mesh_key("12XYZ", &KEYS), MeshKey::Unknown);
        assert_eq!(mesh_key("ROAD", &KEYS), MeshKey::Visual);
    }

    #[test]
    fn physics_id_zero_is_visual() {
        // 0ROAD and 00ROAD are graphics only; 10ROAD and 01ROAD are physical.
        assert_eq!(mesh_key("0ROAD", &KEYS), MeshKey::Visual);
        assert_eq!(mesh_key("00ROAD", &KEYS), MeshKey::Visual);
        assert_eq!(mesh_key("10ROAD", &KEYS), MeshKey::Key("ROAD"));
        assert_eq!(mesh_key("01ROAD", &KEYS), MeshKey::Key("ROAD"));
    }

    #[test]
    fn extra_keys_are_found_in_any_case() {
        // road after GRASS counts; GRS inside GRS-CUT itself does not.
        assert_eq!(extra_keys("1GRASS_road", "GRASS", &KEYS), vec!["ROAD"]);
        assert!(extra_keys("1GRS-CUT-B", "GRS-CUT", &KEYS).is_empty());
        assert!(extra_keys("0GRASS_ROAD", "GRASS", &KEYS).is_empty());
        assert!(extra_keys("1ROAD", "LONGER-THAN-NAME", &KEYS).is_empty());
    }
}
