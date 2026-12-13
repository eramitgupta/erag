// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct SignupWizardForm;

impl Form for SignupWizardForm {
    const KEY: &str = "signup_wizard_form";

    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Account").icon("user").fields(fields![
                TextInput::make("name").required(),
                TextInput::make("email").email().required(),
            ]),
            Fieldset::make("Shipping")
                .icon("truck")
                .fields(fields![TextInput::make("address")]),
            Fieldset::make("Billing")
                .icon("creditCard")
                .fields(fields![TextInput::make("card_holder").required()]),
            Submit::make("Create account").icon("check"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().wizard(true)
    }
}
// #endregion example
