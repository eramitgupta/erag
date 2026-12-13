// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct SignupForm;

impl Form for SignupForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("email").email().required(),
            TextInput::make("password")
                .password()
                .autocomplete("new-password")
                .required(),
            Checkbox::make("newsletter")
                .label("Email me product updates")
                .help("At most twice a month. Unsubscribe any time.")
                .default(true),
            Checkbox::make("terms")
                .label("I agree to the terms of service and privacy policy")
                .required(),
        ]
    }
}
// #endregion example
