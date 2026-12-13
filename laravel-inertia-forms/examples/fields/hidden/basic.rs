// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Hidden, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("email").email().required(),
    Hidden::make("source").default("pricing-page"),
]
// #endregion example
