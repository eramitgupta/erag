// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, TextInput};
use erag_inertia_forms::prelude::*;

Fieldset::make("Shipping address")
    .description("Two columns on larger screens, one on phones.")
    .columns(2)
    .fields(fields![
        TextInput::make("shipping.street").required().column_span(2),
        TextInput::make("shipping.city").required(),
        TextInput::make("shipping.postal_code"),
        Combobox::make("shipping.country").searchable().options([
            ("IN", "India"),
            ("US", "United States"),
            ("DE", "Germany"),
        ]),
        TextInput::make("shipping.phone").tel(),
    ])
// #endregion example
