//! Auto-place for the Decor card (T-272): what a run would do (so the card can show the
//! counts and ask), and doing it as one undo step. Both take the same category and seed, and
//! the same inputs give the same result, so what the card showed is what is applied.

use stb_core::scenery::DecorCategory;
use stb_core::scenery::autoplace::{AutoPlacePlan, plan_counts};

use super::super::{Session, describe_error};

/// The category name that stands for every category.
pub const ALL_CATEGORIES: &str = "all";

/// What an Auto-place run keeps, replaces and adds, and what it could not place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AutoPlaceSummary {
    /// Items in the chosen categories it leaves alone (moved, edited or locked).
    pub kept: usize,
    /// Items it made before and would now replace.
    pub replaced: usize,
    /// New items it would add.
    pub added: usize,
    /// Per rule, how many slots found no spot, as `"3 braking boards"` phrases.
    pub skipped: Vec<String>,
}

/// The categories a card choice `name` stands for: all of them, or the one named.
fn categories_of(name: &str) -> Result<Vec<DecorCategory>, String> {
    if name == ALL_CATEGORIES {
        return Ok(DecorCategory::ALL.to_vec());
    }
    DecorCategory::ALL
        .into_iter()
        .find(|c| c.name() == name)
        .map(|c| vec![c])
        .ok_or_else(|| format!("there is no decor category {name}"))
}

/// The summary of `plan`.
fn summary_of(plan: &AutoPlacePlan) -> AutoPlaceSummary {
    let (kept, replaced, added) = plan_counts(plan);
    AutoPlaceSummary {
        kept,
        replaced,
        added,
        skipped: plan
            .skipped
            .iter()
            .map(|(rule, count)| format!("{count} {}", rule.name()))
            .collect(),
    }
}

impl Session {
    /// What Auto-place would do for category `category` (or [`ALL_CATEGORIES`]) with `seed`,
    /// without changing anything.
    ///
    /// # Errors
    /// An unknown category or a layout too short to place on, as text.
    pub fn auto_place_plan(&self, category: &str, seed: u64) -> Result<AutoPlaceSummary, String> {
        let plan = self
            .editor
            .auto_place_plan(&categories_of(category)?, seed)
            .map_err(describe_error)?;
        Ok(summary_of(&plan))
    }

    /// Runs Auto-place as one undo step and says what it did.
    ///
    /// # Errors
    /// As [`Session::auto_place_plan`], or when the result would pass the structure limit.
    pub fn auto_place_apply(
        &mut self,
        category: &str,
        seed: u64,
    ) -> Result<AutoPlaceSummary, String> {
        let plan = self
            .editor
            .auto_place_plan(&categories_of(category)?, seed)
            .map_err(describe_error)?;
        let now = self.now();
        self.editor
            .apply_auto_place(&plan, now)
            .map_err(describe_error)?;
        Ok(summary_of(&plan))
    }
}

#[cfg(test)]
mod tests;
