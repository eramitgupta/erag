use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Callout, Fieldset, OtpInput, Radio, Slug, Submit, TextInput};
use erag_inertia_forms::prelude::*;
use laravel::validation::Rule;

/// A three-step wizard: each fieldset is a step, checked on the server before moving on.
#[derive(Default)]
pub struct OnboardingWizardForm;

impl Form for OnboardingWizardForm {
    const KEY: &str = "onboarding_wizard_form";

    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Account")
                .description("Create your login")
                .icon("user")
                .fields(fields![
                    TextInput::make("name").required().placeholder("Jane Example"),
                    TextInput::make("email")
                        .email()
                        .required()
                        .placeholder("jane@example.test"),
                    TextInput::make("password").password().required().min_length(8),
                ]),
            Fieldset::make("Workspace")
                .description("Tell us about your team")
                .icon("briefcase")
                .columns(2)
                .fields(fields![
                    TextInput::make("workspace")
                        .label("Workspace name")
                        .required()
                        .placeholder("Acme Studio"),
                    Slug::make("workspace_url")
                        .label("Workspace URL")
                        .from("workspace")
                        .prefix("app.example.test/")
                        .required(),
                    Radio::make("team_size")
                        .options([
                            SelectOption::new(1, "Just me"),
                            SelectOption::new("2-10", "2–10"),
                            SelectOption::new("11-50", "11–50"),
                            SelectOption::new("50+", "50+"),
                        ])
                        .buttons()
                        .default("2-10")
                        .column_span(2),
                ]),
            Fieldset::make("Verify")
                .description("Confirm your email")
                .icon("shield")
                .fields(fields![
                    Callout::make("Check your inbox")
                        .body("We sent a 6-digit code to your email. Use 123456 in this demo.")
                        .info(),
                    OtpInput::make("code")
                        .label("Verification code")
                        .length(6)
                        .group_size(3)
                        .required()
                        .rule(Rule::one_of(["123456"]).message("That code is not right. Use 123456 in this demo.")),
                ]),
            Submit::make("Create account")
                .icon("check")
                .processing_label("Creating…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/onboarding-wizard").wizard(true)
    }
}
