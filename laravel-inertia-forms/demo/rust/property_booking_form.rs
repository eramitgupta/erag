use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{
    CheckboxGroup, Combobox, DatePicker, Fieldset, Radio, Slider, Submit, TextInput, Textarea, TimePicker, Toggle,
};
use erag_inertia_forms::prelude::*;

/// Book a stay: pet details show up when pets are coming along.
#[derive(Default)]
pub struct PropertyBookingForm;

impl Form for PropertyBookingForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Stay").columns(2).fields(fields![
                Combobox::make("property")
                    .required()
                    .options([
                        SelectOption::new("lake_house", "Lake house").description("3 bedrooms, private dock"),
                        SelectOption::new("city_loft", "City loft").description("1 bedroom, walk to everything"),
                        SelectOption::new("forest_cabin", "Forest cabin").description("2 bedrooms, wood stove"),
                    ])
                    .column_span(2),
                DatePicker::make("stay")
                    .label("Check-in and check-out")
                    .range()
                    .required()
                    .min_date(laravel::time::today().to_string())
                    .column_span(2),
                TimePicker::make("arrival")
                    .label("Arrival time")
                    .minute_step(30)
                    .min_time("14:00")
                    .max_time("22:00")
                    .clearable(),
                Slider::make("guests").min(1).max(8).default(2),
            ]),
            Fieldset::make("Extras").columns(2).fields(fields![
                Radio::make("bed_setup")
                    .options([("double", "Double bed"), ("twin", "Twin beds")])
                    .buttons()
                    .default("double"),
                CheckboxGroup::make("extras")
                    .options([
                        ("breakfast", "Breakfast"),
                        ("pickup", "Airport pickup"),
                        ("late_checkout", "Late checkout")
                    ])
                    .buttons(),
                Toggle::make("pets")
                    .label("Travelling with pets")
                    .on_label("Yes")
                    .off_label("No"),
                TextInput::make("pet_details")
                    .placeholder("One small dog")
                    .required()
                    .visible_when("pets", Op::Truthy)
                    .clear_when_hidden(),
                Textarea::make("requests")
                    .label("Special requests")
                    .rows(3)
                    .max_length(300)
                    .show_character_count()
                    .column_span(2),
            ]),
            Submit::make("Request booking").processing_label("Requesting…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/property-booking")
    }
}
