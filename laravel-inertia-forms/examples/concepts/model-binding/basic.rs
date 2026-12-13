// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;
use serde_json::json;

#[derive(Default)]
pub struct PostForm;

impl Form for PostForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("title").required(),
            Textarea::make("excerpt").rows(2),
            TextInput::make("author").default("Editorial team"),
            Submit::make("Save post"),
        ]
    }
}

PostForm::make().bind(&json!({
    "title": "Shipping forms from PHP",
    "excerpt": "One class describes the fields, the rules and the layout.",
}))?
// #endregion example
