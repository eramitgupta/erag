//! Names the Radio page's snippets use: the `Plan` enum of `options(Plan::options())`.

use erag_inertia_forms::Choice;
use serde::Serialize;

/// The app's plans, as `src/enums/plan.rs` might define them.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Pro,
    Team,
}

impl Choice for Plan {
    fn cases() -> Vec<Self> {
        vec![Self::Free, Self::Pro, Self::Team]
    }
}
