// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, Fieldset, Submit, TextInput};
use erag_inertia_forms::prelude::*;

#[derive(Default)]
pub struct CheckoutForm;

impl Form for CheckoutForm {
    fn fields(&self) -> Vec<Item> {
        fields![
            Fieldset::make("Contact").columns(2).fields(fields![
                TextInput::make("name").required(),
                TextInput::make("email").email().required(),
            ]),
            Fieldset::make("Shipping address").columns(3).fields(fields![
                TextInput::make("shipping.street").required().column_span(3),
                TextInput::make("shipping.city").required(),
                TextInput::make("shipping.state"),
                TextInput::make("shipping.postal_code"),
                Checkbox::make("billing_differs")
                    .label("Bill to a different address")
                    .column_span(3),
            ]),
            Fieldset::make("Billing address")
                .description("Only shown when billing differs.")
                .visible_when("billing_differs", true)
                .columns(2)
                .fields(fields![
                    TextInput::make("billing.street").required().column_span(2),
                    TextInput::make("billing.city").required(),
                    TextInput::make("billing.postal_code"),
                ]),
            Submit::make("Place order"),
        ]
    }
}
// #endregion example
