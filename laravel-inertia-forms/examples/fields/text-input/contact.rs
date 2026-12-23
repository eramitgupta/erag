// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, TextInput};
use erag_inertia_forms::prelude::*;

Fieldset::make("Contact details").columns(2).fields(fields![
    TextInput::make("name").required().max_length(100).autocomplete("name"),
    TextInput::make("company").autocomplete("organization"),
    TextInput::make("email").email().required().autocomplete("email"),
    TextInput::make("phone")
        .tel()
        .autocomplete("tel")
        .placeholder("+91 98765 43210"),
    TextInput::make("website")
        .url()
        .placeholder("https://example.test")
        .column_span(2),
    TextInput::make("budget")
        .number()
        .min(500)
        .max(100_000)
        .step(100)
        .prefix("$")
        .suffix("USD")
        .help("Between 500 and 100,000.")
        .column_span(2),
])
// #endregion example
