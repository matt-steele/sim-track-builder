//! The editor's export problems in the session (T-256, T-258): what the problems list
//! shows, and the places an export refusal adds to its text.

use stb_core::editor::Problem;

use super::Session;

/// What the export refusal says before the list of places.
pub const WHERE_PREFIX: &str = "Where to look: ";
/// Separates one problem from the next in an export refusal.
pub const WHERE_SEPARATOR: &str = "; ";

/// One problem as the UI lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProblemView {
    /// `kerb`, `area`, `wall`, `sector` or `road`.
    pub kind: &'static str,
    /// The id of the thing concerned.
    pub id: String,
    /// What is wrong, with its place in words.
    pub message: String,
    /// Map position to centre on (x east, y south, metres), when it has a place.
    pub at: Option<[f32; 2]>,
}

/// `failure` followed by where each of `problems` lies, so a refusal says where to look.
/// `failure` alone when there are none.
#[must_use]
pub fn with_places(failure: &str, problems: &[Problem]) -> String {
    // Nothing to add for an export that failed for a reason the editor cannot see.
    if problems.is_empty() {
        return failure.to_owned();
    }
    let places: Vec<String> = problems.iter().map(Problem::located_message).collect();
    format!("{failure}. {WHERE_PREFIX}{}", places.join(WHERE_SEPARATOR))
}

impl Session {
    /// Every problem in the layout that would fail an export, for the problems list.
    #[must_use]
    pub fn problem_views(&self) -> Vec<ProblemView> {
        self.editor
            .export_problems()
            .into_iter()
            .map(|p| ProblemView {
                kind: p.kind.name(),
                message: p.located_message(),
                // Map points are single precision; the UI never needs more.
                #[allow(clippy::cast_possible_truncation)]
                at: p.at.map(|[x, y]| [x as f32, y as f32]),
                id: p.id,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
