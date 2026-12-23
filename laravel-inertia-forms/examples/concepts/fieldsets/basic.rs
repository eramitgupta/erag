// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, TextInput};
use erag_inertia_forms::prelude::*;

Fieldset::make("Shipping address")
    .description("Where should we send your order?")
    .fields(fields![
        TextInput::make("shipping.street").required(),
        TextInput::make("shipping.city"),
        TextInput::make("shipping.postal_code"),
    ])
// #endregion example
