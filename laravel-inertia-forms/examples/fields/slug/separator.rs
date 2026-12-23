// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Slug, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("name").label("Full name"),
    Slug::make("username")
        .from("name")
        .prefix("@")
        .separator('_')
        .max_length(20),
]
// #endregion example
