use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Combobox, Fieldset, FileUpload, Radio, Slider, Submit, TagsInput, TextInput, Textarea, Toggle,
};
use erag_inertia_forms::prelude::*;

/// Triage a support ticket: critical issues ask for an on-call phone number.
#[derive(Default)]
pub struct SupportTriageForm;

impl Form for SupportTriageForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Ticket").columns(2).fields(fields![
                TextInput::make("requester_email")
                    .email()
                    .required()
                    .placeholder("customer@example.com"),
                Combobox::make("area")
                    .label("Product area")
                    .required()
                    .clearable()
                    .options([
                        SelectOption::new("billing", "Billing").description("Invoices, cards and refunds"),
                        SelectOption::new("auth", "Login & access").description("Passwords, SSO and 2FA"),
                        SelectOption::new("api", "API").description("Tokens, limits and webhooks"),
                        SelectOption::new("other", "Something else").description("Anything not listed"),
                    ]),
                Radio::make("severity")
                    .options([
                        ("low", "Low"),
                        ("medium", "Medium"),
                        ("high", "High"),
                        ("critical", "Critical")
                    ])
                    .buttons()
                    .default("medium")
                    .column_span(2),
                TextInput::make("on_call_phone")
                    .tel()
                    .required()
                    .placeholder("+91 98765 43210")
                    .visible_when("severity", "critical")
                    .clear_when_hidden()
                    .column_span(2),
                Slider::make("affected_users")
                    .min(1)
                    .max(500)
                    .step(1)
                    .default(10)
                    .column_span(2),
            ]),
            Fieldset::make("Details").fields(fields![
                Textarea::make("steps")
                    .label("Steps to reproduce")
                    .required()
                    .rows(4)
                    .auto_resize(),
                TagsInput::make("labels")
                    .suggestions(["bug", "regression", "billing", "login", "performance"])
                    .max_tags(5),
                FileUpload::make("screenshots")
                    .image()
                    .multiple()
                    .max_files(3)
                    .max_size(2048),
                Toggle::make("escalate")
                    .label("Escalate to engineering")
                    .on_label("Yes")
                    .off_label("No"),
            ]),
            Submit::make("Create ticket").processing_label("Creating…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/support-triage")
    }
}
