use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, Radio, Submit, TextInput, Textarea};
use erag_inertia_forms::prelude::*;

use crate::forms::fields::{CodeInput, QuantityStepper, Rating};

/// Three custom fields (Rating, CodeInput, QuantityStepper) mixed with built-in ones.
#[derive(Default)]
pub struct CustomFieldsForm;

impl Form for CustomFieldsForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Order")
                .description("QuantityStepper is a custom field with min, max and a unit.")
                .columns(2)
                .fields(fields![
                    Radio::make("ticket")
                        .options([
                            SelectOption::new("standard", "Standard").description("$49 per ticket"),
                            SelectOption::new("vip", "VIP").description("$129, front rows and lounge"),
                        ])
                        .default("standard")
                        .columns(2)
                        .column_span(2),
                    QuantityStepper::make("tickets")
                        .min(1)
                        .max(10)
                        .unit("tickets")
                        .default(2)
                        .required(),
                    QuantityStepper::make("parking")
                        .label("Parking spots")
                        .min(0)
                        .max(4)
                        .unit("spots"),
                ]),
            Fieldset::make("Verify")
                .description("CodeInput is a custom field: one box per digit, with paste support.")
                .fields(fields![
                    TextInput::make("email")
                        .email()
                        .required()
                        .placeholder("jane@example.com"),
                    CodeInput::make("code")
                        .label("Verification code")
                        .length(6)
                        .required()
                        .help("Use 123456 in this demo."),
                ]),
            Fieldset::make("Feedback")
                .description("Rating is a custom field with keyboard support.")
                .fields(fields![
                    Rating::make("rating")
                        .label("How was the booking experience?")
                        .stars(5)
                        .required(),
                    Textarea::make("comment")
                        .rows(3)
                        .max_length(200)
                        .show_character_count()
                        .visible_when("rating", Op::Lte.value(3))
                        .help("Shown when the rating is 3 stars or less."),
                ]),
            Submit::make("Book tickets").processing_label("Booking…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new().url("/custom-fields")
    }
}
