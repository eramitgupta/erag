// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{IconPosition, Submit, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("email").email().required(),
    TextInput::make("password").password().required(),
    Submit::make("Sign in")
        .icon("arrowRight")
        .icon_position(IconPosition::Right)
        .processing_label("Signing in…")
        .full_width(),
]
// #endregion example
