// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::TextInput;
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("name").required().max_length(100),
    TextInput::make("email").email().required(),
]
// #endregion example
