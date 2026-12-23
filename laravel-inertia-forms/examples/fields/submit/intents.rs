// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{IconPosition, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("title").required(),
    Textarea::make("body").rows(3),
    Submit::make("Save draft").secondary().icon("save").intent("draft"),
    Submit::make("Publish")
        .icon("send")
        .icon_position(IconPosition::Right)
        .intent("publish")
        .processing_label("Publishing…"),
]
// #endregion example
