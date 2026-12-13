// #region example
use erag_inertia_forms::fields::KeyValue;
use erag_inertia_forms::prelude::*;
use serde_json::json;

KeyValue::make("limits")
    .label("API limits")
    .key_label("Limit")
    .default(json!({
        "requests_per_minute": "60",
        "burst": "10",
        "daily_quota": "10000",
    }))
    .editable_keys(false)
    .addable(false)
    .deletable(false)
    .reorderable(false)
    .max_value_length(10)
    .help("Only the values can be changed.")
// #endregion example
