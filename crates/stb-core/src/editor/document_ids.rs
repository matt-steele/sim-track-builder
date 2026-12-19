//! Choosing the element ids of a new document.

use super::document::ID_PREFIX;

/// `ids` when there is one unique, non-empty id per element (`n` of them); otherwise new ids.
pub(super) fn usable_ids(ids: Vec<String>, n: usize) -> Vec<String> {
    let mut unique: Vec<&String> = ids.iter().collect();
    unique.sort();
    unique.dedup();
    if ids.len() == n && unique.len() == n && ids.iter().all(|id| !id.is_empty()) {
        ids
    } else {
        (1..=n).map(|i| format!("{ID_PREFIX}{i}")).collect()
    }
}
