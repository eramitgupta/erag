// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, Fieldset, TextInput, Toggle};
use erag_inertia_forms::prelude::*;

fields![
    Fieldset::make("Profile").columns(2).fields(fields![
        TextInput::make("name").required(),
        TextInput::make("email").email().required(),
    ]),
    // In your app: .authorize(user.is_admin())
    Fieldset::make("Admin").authorize(false).fields(fields![
        Toggle::make("is_verified"),
        Combobox::make("plan").options([("free", "Free"), ("pro", "Pro")]),
    ]),
]
// #endregion example
