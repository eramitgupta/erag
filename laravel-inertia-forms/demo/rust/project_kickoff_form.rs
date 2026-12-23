use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{CheckboxGroup, Combobox, DatePicker, Fieldset, FileUpload, Radio, Submit, TextInput};
use erag_inertia_forms::prelude::*;

/// Kick off a client project: business details only show up for business clients.
#[derive(Default)]
pub struct ProjectKickoffForm;

impl Form for ProjectKickoffForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Project").columns(2).fields(fields![
                TextInput::make("project_name")
                    .required()
                    .max_length(80)
                    .placeholder("Acme redesign"),
                TextInput::make("contact_email").email().required(),
                Combobox::make("client_type")
                    .options([("personal", "Personal"), ("business", "Business")])
                    .default("personal"),
                TextInput::make("company")
                    .required()
                    .visible_when("client_type", "business")
                    .clear_when_hidden(),
                TextInput::make("budget").number().min(100).prefix("$"),
                DatePicker::make("deadline")
                    .min_date(laravel::time::today().to_string())
                    .clearable(),
            ]),
            Fieldset::make("Scope").fields(fields![
                Radio::make("priority")
                    .options([
                        SelectOption::new("low", "Low").description("Whenever there is time."),
                        SelectOption::new("high", "High").description("Needs attention this week."),
                    ])
                    .default("low")
                    .columns(2),
                Combobox::make("stack")
                    .label("Tech stack")
                    .multiple()
                    .searchable()
                    .clearable()
                    .options(["Laravel", "Inertia", "React", "Vue", "Svelte", "Tailwind CSS"]),
                CheckboxGroup::make("services")
                    .options([("design", "Design"), ("build", "Build"), ("hosting", "Hosting")])
                    .buttons(),
                FileUpload::make("brief")
                    .accept(["pdf", "docx"])
                    .max_size(2048)
                    .help("Optional project brief."),
            ]),
            Submit::make("Start project").processing_label("Starting…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/project-kickoff")
    }
}
