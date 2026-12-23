// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Checkbox, TextInput};
use erag_inertia_forms::prelude::*;
use laravel::validation::{DatabaseRules, Rule};

fields![
    TextInput::make("username")
        .required()
        .min_length(3)
        .max_length(20)
        .rules([Rule::alpha_dash()])
        .rule(Rule::unique_in::<String>("users", "username").into()),
    TextInput::make("email").email().required(),
    TextInput::make("website")
        .url()
        .help("Optional. Gets nullable, so an empty value passes."),
    Checkbox::make("terms").label("I agree to the terms").required(),
]
// #endregion example
