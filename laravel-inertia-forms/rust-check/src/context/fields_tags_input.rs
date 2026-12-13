//! The names the tags input page's snippets use: a `Skill` model and a product form.

use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{TagsInput, TextInput};
use erag_inertia_forms::prelude::*;
use laravel::model::model;

/// A skill, as `src/models/skill.rs` would define it.
#[model]
pub struct Skill {
    pub id: i64,
    pub name: String,
}

/// A stand-in for the product form of the page's bound-values example.
#[derive(Default)]
pub struct ProductForm;

impl Form for ProductForm {
    fn fields(&self) -> Vec<Item> {
        fields![TextInput::make("name").required(), TagsInput::make("tags").required()]
    }
}
