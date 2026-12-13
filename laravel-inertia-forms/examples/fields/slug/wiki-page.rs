// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, Slug, TextInput};
use erag_inertia_forms::prelude::*;

Fieldset::make("Wiki page").fields(fields![
    TextInput::make("title").required().max_length(120),
    Slug::make("path")
        .from("title")
        .prefix("wiki.example.test/")
        .separator('_')
        .keep_case()
        .max_length(60)
        .required()
        .help("Keeps capitals, like Getting_Started. Edit it to use a custom path."),
])
// #endregion example
