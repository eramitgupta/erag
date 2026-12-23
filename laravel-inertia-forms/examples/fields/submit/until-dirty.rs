// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;
use serde_json::json;

#[derive(Default)]
pub struct EditProfileForm;

impl Form for EditProfileForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("name").required(),
            TextInput::make("email").email().required(),
            Submit::make("Save changes").icon("check").disable_until_dirty(),
        ]
    }
}

EditProfileForm::make().bind(&json!({
    "name": "Ada Lovelace",
    "email": "ada@example.com",
}))?
// #endregion example
