use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    CheckboxGroup, ColorPicker, DatePicker, Fieldset, FileUpload, Radio, Submit, TextInput, Textarea, Toggle,
};
use erag_inertia_forms::prelude::*;

/// Launch a product: pricing tier, channels and a press kit when press is picked.
#[derive(Default)]
pub struct ProductLaunchForm;

impl Form for ProductLaunchForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Product").columns(2).fields(fields![
                TextInput::make("product_name")
                    .required()
                    .placeholder("Aurora headphones")
                    .clearable(),
                TextInput::make("price")
                    .number()
                    .min(0)
                    .step("0.01")
                    .prefix("$")
                    .required(),
                Radio::make("tier")
                    .options([("free", "Free"), ("pro", "Pro"), ("enterprise", "Enterprise")])
                    .buttons()
                    .default("pro"),
                DatePicker::make("launch_date")
                    .required()
                    .min_date(laravel::time::today().to_string())
                    .clearable(),
                Textarea::make("tagline")
                    .rows(2)
                    .max_length(120)
                    .show_character_count()
                    .column_span(2),
            ]),
            Fieldset::make("Go to market").columns(2).fields(fields![
                CheckboxGroup::make("channels")
                    .options([
                        ("email", "Email"),
                        ("blog", "Blog"),
                        ("social", "Social"),
                        ("press", "Press")
                    ])
                    .buttons()
                    .required()
                    .column_span(2),
                FileUpload::make("press_kit")
                    .accept(["pdf", "zip"])
                    .max_size(5120)
                    .visible_when("channels", Op::Contains.value("press"))
                    .column_span(2),
                ColorPicker::make("brand_color")
                    .swatches(["#4f46e5", "#0ea5e9", "#10b981", "#f59e0b", "#e11d48"])
                    .default("#4f46e5"),
                Toggle::make("announce")
                    .label("Announce on launch day")
                    .on_label("Yes")
                    .off_label("No")
                    .default(true),
            ]),
            Submit::make("Schedule launch").processing_label("Scheduling…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/product-launch")
    }
}
