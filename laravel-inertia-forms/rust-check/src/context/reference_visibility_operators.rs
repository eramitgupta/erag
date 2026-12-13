//! Names the snippets of `reference/visibility-operators` use without defining them.

use serde::Serialize;

/// A plan whose cases serialize to `"free"` and `"pro"`, like a PHP backed enum's values.
#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Plan {
    Free,
    Pro,
}
