// #region example
use erag_inertia_forms::fields::KeyValue;
use erag_inertia_forms::prelude::*;

KeyValue::make("headers")
    .label("Request headers")
    .key_label("Header")
    .value_label("Value")
    .key_placeholder("X-Api-Version")
    .value_placeholder("2024-06-01")
    .add_action_label("Add header")
    .max_items(5)
    .max_key_length(64)
// #endregion example
