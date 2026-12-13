// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Slug, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("title").required(),
    Slug::make("slug").from("title").prefix("example.test/blog/").required(),
]
// #endregion example
