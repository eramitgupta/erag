use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    CheckboxGroup, ColorPicker, Combobox, DatePicker, Fieldset, Radio, Slider, Submit, TagsInput, TextInput,
};
use erag_inertia_forms::prelude::*;

/// Plan a marketing campaign: audiences, flight dates, channels and UTM tags.
#[derive(Default)]
pub struct CampaignPlanForm;

impl Form for CampaignPlanForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Campaign").columns(2).fields(fields![
                TextInput::make("campaign_name")
                    .required()
                    .placeholder("Autumn sale")
                    .clearable(),
                Radio::make("goal")
                    .options([("awareness", "Awareness"), ("leads", "Leads"), ("sales", "Sales")])
                    .buttons()
                    .default("leads"),
                Combobox::make("audiences")
                    .multiple()
                    .searchable()
                    .clearable()
                    .required()
                    .options([
                        "New visitors",
                        "Returning customers",
                        "Newsletter subscribers",
                        "Trial users",
                        "Churned users"
                    ])
                    .column_span(2),
                DatePicker::make("flight")
                    .label("Flight dates")
                    .range()
                    .required()
                    .column_span(2),
            ]),
            Fieldset::make("Budget").columns(2).fields(fields![
                TextInput::make("budget")
                    .number()
                    .min(0)
                    .prefix("$")
                    .suffix("USD")
                    .required(),
                Slider::make("daily_cap")
                    .label("Daily cap")
                    .min(0)
                    .max(100)
                    .step(5)
                    .suffix("%")
                    .default(25),
                CheckboxGroup::make("channels")
                    .options([
                        ("search", "Search"),
                        ("social", "Social"),
                        ("display", "Display"),
                        ("email", "Email"),
                        ("video", "Video"),
                    ])
                    .buttons()
                    .column_span(2),
                TagsInput::make("utm_tags")
                    .label("UTM tags")
                    .suggestions(["autumn", "sale", "retargeting", "brand"])
                    .max_tags(6)
                    .column_span(2),
                ColorPicker::make("creative_color")
                    .swatches(["#e11d48", "#f59e0b", "#10b981", "#0ea5e9", "#7c3aed"])
                    .default("#e11d48"),
            ]),
            Submit::make("Save plan").processing_label("Saving…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/campaign-plan")
    }
}
