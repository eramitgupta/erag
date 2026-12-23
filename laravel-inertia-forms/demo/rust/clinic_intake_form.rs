use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    Checkbox, CheckboxGroup, Combobox, DatePicker, Fieldset, Slider, Submit, TagsInput, TextInput, Toggle,
};
use erag_inertia_forms::prelude::*;
use laravel::validation::Rule;

/// Patient intake: insurance details appear only when the patient is insured.
#[derive(Default)]
pub struct ClinicIntakeForm;

impl Form for ClinicIntakeForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Patient").columns(2).fields(fields![
                TextInput::make("patient_name").required().placeholder("Jane Doe"),
                DatePicker::make("birthday")
                    .label("Date of birth")
                    .required()
                    .max_date(laravel::time::today().to_string()),
                TextInput::make("phone").tel().required(),
                Combobox::make("reason").label("Reason for visit").required().options([
                    SelectOption::new("checkup", "General check-up").description("Routine visit"),
                    SelectOption::new("follow_up", "Follow-up").description("After a previous visit"),
                    SelectOption::new("new_issue", "New problem").description("Something new to look at"),
                ]),
            ]),
            Fieldset::make("Symptoms").columns(2).fields(fields![
                CheckboxGroup::make("symptoms")
                    .options([
                        ("fever", "Fever"),
                        ("cough", "Cough"),
                        ("headache", "Headache"),
                        ("fatigue", "Fatigue"),
                        ("nausea", "Nausea"),
                    ])
                    .inline()
                    .column_span(2),
                Slider::make("pain_level").min(0).max(10).default(0).column_span(2),
                TagsInput::make("allergies")
                    .suggestions(["penicillin", "peanuts", "latex", "pollen"])
                    .column_span(2),
                DatePicker::make("appointment_at")
                    .label("Preferred appointment")
                    .with_time()
                    .min_date(laravel::time::today().to_string())
                    .clearable(),
                Toggle::make("insured")
                    .label("I have insurance")
                    .on_label("Yes")
                    .off_label("No"),
                TextInput::make("insurance_number")
                    .required()
                    .visible_when("insured", Op::Truthy)
                    .clear_when_hidden()
                    .column_span(2),
            ]),
            Checkbox::make("consent")
                .label("I consent to the clinic storing this information")
                .rule(Rule::accepted()),
            Submit::make("Send intake form").processing_label("Sending…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/clinic-intake")
    }
}
