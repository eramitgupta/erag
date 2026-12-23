// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct SupportRequestForm;

impl Form for SupportRequestForm {
    const KEY: &str = "support_request_form";

    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("About you").fields(fields![
                TextInput::make("name").required(),
                TextInput::make("email").email().required(),
            ]),
            Fieldset::make("Your question").fields(fields![
                TextInput::make("subject").required(),
                Textarea::make("message").rows(4).required(),
            ]),
            Submit::make("Send request"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().wizard(true)
    }
}
// #endregion example
