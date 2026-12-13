// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct NewsletterForm;

impl Form for NewsletterForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("email")
                .email()
                .placeholder("you@example.com")
                .required(),
            Submit::make("Subscribe"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/newsletter")
    }
}
// #endregion example
