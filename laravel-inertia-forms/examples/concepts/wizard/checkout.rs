// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, DatePicker, Fieldset, Radio, Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct CheckoutForm;

impl Form for CheckoutForm {
    const KEY: &str = "checkout_form";

    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Order")
                .description("How do you want it?")
                .icon("fileText")
                .fields(fields![
                    TextInput::make("quantity")
                        .number()
                        .min(1)
                        .max(10)
                        .default(1)
                        .required(),
                    Radio::make("delivery")
                        .buttons()
                        .default("ship")
                        .required()
                        .options([("ship", "Ship to me"), ("pickup", "Pick up in store")]),
                ]),
            Fieldset::make("Shipping")
                .description("Only when shipping")
                .icon("mapPin")
                .visible_when("delivery", "ship")
                .columns(2)
                .fields(fields![
                    TextInput::make("shipping.street").required().column_span(2),
                    TextInput::make("shipping.city").required(),
                    TextInput::make("shipping.postal_code").required(),
                ]),
            Fieldset::make("Pickup")
                .description("Only when picking up")
                .icon("home")
                .visible_when("delivery", "pickup")
                .fields(fields![DatePicker::make("pickup_date").required()]),
            Fieldset::make("Payment")
                .description("Card details")
                .icon("creditCard")
                .columns(2)
                .fields(fields![
                    TextInput::make("card.number")
                        .label("Card number")
                        .required()
                        .column_span(2),
                    TextInput::make("card.expiry").label("Expiry (MM/YY)").required(),
                    TextInput::make("card.cvc").label("CVC").required(),
                    Checkbox::make("terms")
                        .label("I accept the terms of sale")
                        .required()
                        .column_span(2),
                ]),
            Submit::make("Place order").processing_label("Placing order…"),
        ]
    }

    fn settings(&self) -> Settings {
        Settings::new()
            .wizard(true)
            .next_label("Next step")
            .back_label("Go back")
    }
}
// #endregion example
