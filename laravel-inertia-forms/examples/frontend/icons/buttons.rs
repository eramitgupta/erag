// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{IconPosition, Submit, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("email").email().required(),
    Submit::make("Invite user").icon("user"),
    Submit::make("Add to cart").secondary().icon("shopping-cart"),
    Submit::make("Launch")
        .outline()
        .icon("rocket")
        .icon_position(IconPosition::Right),
]
// #endregion example
