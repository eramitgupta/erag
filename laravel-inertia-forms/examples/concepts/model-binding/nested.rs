// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, Submit, TextInput};
use erag_inertia_forms::prelude::*;
use serde_json::json;

#[derive(Default)]
pub struct SettingsForm;

impl Form for SettingsForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            TextInput::make("team_name").required(),
            Fieldset::make("Address").columns(2).fields(fields![
                TextInput::make("address.street").column_span(2),
                TextInput::make("address.city"),
                Combobox::make("address.country").options([("IN", "India"), ("US", "United States")]),
            ]),
            TextInput::make("billing.email").email().default("billing@example.com"),
            Submit::make("Save settings"),
        ]
    }
}

SettingsForm::make().bind(&json!({
    // For example team.settings, stored as JSON.
    "team_name": "Acme",
    "address": {"street": "12 MG Road", "city": "Bengaluru", "country": "IN"},
    "billing": {"email": null},
}))?
// #endregion example
