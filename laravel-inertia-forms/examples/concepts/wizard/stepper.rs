// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, OtpInput, Slug, Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct SignupForm;

impl Form for SignupForm {
    const KEY: &str = "signup_form";

    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Account")
                .description("Your login details")
                .icon("user")
                .fields(fields![
                    TextInput::make("name").required(),
                    TextInput::make("email").email().required(),
                    TextInput::make("password").password().min_length(8).required(),
                ]),
            Fieldset::make("Workspace")
                .description("Name your team space")
                .icon("briefcase")
                .columns(2)
                .fields(fields![
                    TextInput::make("workspace").required(),
                    Combobox::make("team_size").options(["1-10", "11-50", "51-200", "200+"]),
                    Slug::make("workspace_url")
                        .from("workspace")
                        .prefix("app.example.test/")
                        .required()
                        .column_span(2),
                ]),
            Fieldset::make("Verify")
                .description("Enter the code we emailed you")
                .icon("shield")
                .fields(fields![OtpInput::make("code").length(6).required()]),
            Submit::make("Create account").processing_label("Creating…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().wizard(true).next_label("Next").back_label("Previous")
    }
}
// #endregion example
