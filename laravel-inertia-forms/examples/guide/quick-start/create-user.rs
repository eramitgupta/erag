// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, Submit, TextInput, Toggle};
use erag_inertia_forms::prelude::*;
use laravel::validation::{DatabaseRules, Rule};

use crate::models::User;

#[derive(Default)]
pub struct CreateUserForm;

impl Form for CreateUserForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Account").columns(2).fields(fields![
                TextInput::make("name").required().max_length(100),
                TextInput::make("email")
                    .email()
                    .required()
                    .rule(Rule::unique(User::email).into()),
                TextInput::make("password").password().required().min_length(8),
                Combobox::make("role")
                    .options([("admin", "Admin"), ("editor", "Editor")])
                    .required(),
            ]),
            Toggle::make("send_welcome_email").default(true),
            Submit::make("Create user").processing_label("Creating…"),
        ]
    }
}
// #endregion example
