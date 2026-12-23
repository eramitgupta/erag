// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Radio, TextInput};
use erag_inertia_forms::prelude::*;

fields![
    Radio::make("contact_method")
        .inline()
        .default("email")
        .options([("email", "Email"), ("phone", "Phone")]),
    TextInput::make("email")
        .email()
        .required()
        .visible_when("contact_method", "email"),
    TextInput::make("phone")
        .tel()
        .required()
        .visible_when("contact_method", "phone"),
]
// #endregion example
