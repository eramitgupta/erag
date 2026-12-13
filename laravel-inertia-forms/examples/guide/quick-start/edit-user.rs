// #region example
use erag_inertia_forms::fields::{CheckboxGroup, Combobox, Fieldset, Submit, TextInput, Toggle};
use erag_inertia_forms::prelude::*;
use erag_inertia_forms::{FormInstance, fields};
use serde_json::json;

#[derive(Default)]
pub struct UserForm {
    /// Set when the form edits an existing user.
    pub editing: bool,
}

impl Form for UserForm {
    fn fields(&self) -> Vec<Item> {
        let editing = self.editing;

        fields![
            Fieldset::make("Account").columns(2).fields(fields![
                TextInput::make("name").required().max_length(100),
                TextInput::make("email")
                    .email()
                    .required()
                    .when(editing, |field| field.readonly()),
                TextInput::make("password")
                    .password()
                    .required()
                    .min_length(8)
                    .authorized_unless(editing),
                Combobox::make("role")
                    .options([("admin", "Admin"), ("editor", "Editor")])
                    .required(),
                CheckboxGroup::make("sections")
                    .label("Sections this editor can publish to")
                    .inline()
                    .options([("news", "News"), ("sport", "Sport"), ("culture", "Culture")])
                    .required()
                    .visible_when("role", "editor")
                    .column_span(2),
            ]),
            Toggle::make("send_welcome_email")
                .default(true)
                .authorized_unless(editing),
            Submit::make(if editing { "Save user" } else { "Create user" }).processing_label("Saving…"),
        ]
    }
}

// In the edit handler: FormInstance::new(UserForm { editing: true }).bind(&user)?
FormInstance::new(UserForm { editing: true }).bind(&json!({
    "name": "Jane Cooper",
    "email": "jane@example.com",
    "role": "editor",
    "sections": ["news", "culture"],
}))?
// #endregion example
