// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Repeater, TextInput, Toggle};
use erag_inertia_forms::prelude::*;
use serde_json::json;

Repeater::make("contacts")
    .label("Project contacts")
    .item_label("Contact")
    .add_action_label("Add a contact")
    .title_from("name")
    .columns(2)
    .min_items(1)
    .max_items(4)
    .collapsed()
    .default(json!([
        {"name": "Aisha Khan", "email": "aisha@example.com", "role": "owner", "notify": true},
        {"name": "Ravi Mehta", "email": "ravi@example.com", "role": "reviewer"},
    ]))
    .fields(fields![
        TextInput::make("name").required(),
        TextInput::make("email").email().required(),
        Combobox::make("role")
            .options([("owner", "Owner"), ("reviewer", "Reviewer"), ("viewer", "Viewer")])
            .required(),
        Toggle::make("notify").label("Email updates"),
    ])
// #endregion example
