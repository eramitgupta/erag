// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{TagsInput, TextInput};
use erag_inertia_forms::prelude::*;
use serde_json::json;

#[derive(Default)]
pub struct ProductForm;

impl Form for ProductForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required(),
            TagsInput::make("tags")
                .required()
                .suggestions(["carry-on", "water-resistant", "lightweight", "laptop-sleeve"])
                .max_tags(8)
                .max_tag_length(30),
            TagsInput::make("search_aliases")
                .reorderable(false)
                .help("Other words shoppers use for this product."),
        ]
    }
}

ProductForm::make().bind(&json!({
    "name": "Cabin backpack",
    "tags": "carry-on, water-resistant",
}))?
// #endregion example
