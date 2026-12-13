use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, DatePicker, Fieldset, Radio, Submit, TagsInput, TextInput};
use erag_inertia_forms::prelude::*;

/// Open a role: office location only matters when the role is not remote.
#[derive(Default)]
pub struct HiringPipelineForm;

impl Form for HiringPipelineForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Role").columns(2).fields(fields![
                TextInput::make("role_title")
                    .required()
                    .placeholder("Senior Laravel developer"),
                Combobox::make("department").required().options([
                    "Engineering",
                    "Design",
                    "Product",
                    "Marketing",
                    "Support"
                ]),
                Radio::make("employment")
                    .options([
                        ("full_time", "Full-time"),
                        ("part_time", "Part-time"),
                        ("contract", "Contract")
                    ])
                    .buttons()
                    .default("full_time")
                    .column_span(2),
                TextInput::make("salary_min").number().min(0).prefix("$").suffix("/yr"),
                TextInput::make("salary_max").number().min(0).prefix("$").suffix("/yr"),
            ]),
            Fieldset::make("Location").columns(2).fields(fields![
                Radio::make("workplace")
                    .options([
                        SelectOption::new("remote", "Remote").description("Work from anywhere"),
                        SelectOption::new("hybrid", "Hybrid").description("Two days in the office"),
                        SelectOption::new("onsite", "On-site").description("Every day in the office"),
                    ])
                    .default("remote")
                    .columns(3)
                    .column_span(2),
                Combobox::make("office")
                    .required()
                    .searchable()
                    .options(["Bengaluru", "Berlin", "London", "New York", "Singapore"])
                    .visible_when("workplace", Op::NotEq.value("remote"))
                    .clear_when_hidden(),
                DatePicker::make("start_date")
                    .min_date(laravel::time::today().to_string())
                    .clearable(),
            ]),
            Fieldset::make("Pipeline").fields(fields![
                Combobox::make("skills")
                    .multiple()
                    .searchable()
                    .clearable()
                    .options(["PHP", "Laravel", "Inertia", "React", "Vue", "SQL", "Testing", "AWS"]),
                TagsInput::make("stages")
                    .reorderable(true)
                    .default(["Screening", "Technical interview", "Team interview", "Offer"])
                    .help("Drag the stages into order."),
            ]),
            Submit::make("Open role").processing_label("Opening…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/hiring-pipeline")
    }
}
