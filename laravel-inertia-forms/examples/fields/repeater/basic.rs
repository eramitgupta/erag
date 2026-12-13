// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Repeater, TextInput};
use erag_inertia_forms::prelude::*;

Repeater::make("links").item_label("Link").fields(fields![
    TextInput::make("label").required(),
    TextInput::make("url").label("URL").url().required(),
])
// #endregion example
