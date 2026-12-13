// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::TextInput;
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("price").number().min(0).step(0.01).prefix("$"),
    TextInput::make("weight").number().min(0).suffix("kg"),
    TextInput::make("subdomain").prefix("https://").suffix(".example.test"),
    TextInput::make("password")
        .password()
        .autocomplete("new-password")
        .min_length(8),
    TextInput::make("keyword")
        .search()
        .placeholder("Search products…")
        .clearable(),
]
// #endregion example
