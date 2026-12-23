// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{TextInput, Textarea};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("name").required(),
    TextInput::make("email").email().required(),
    // In your app: .authorized_when(user.can(SalaryPolicy::manage, ()).await?)
    TextInput::make("salary").number().prefix("€").authorized_when(false),
    // In your app: .authorized_unless(user.is_guest())
    Textarea::make("notes").rows(2).authorized_unless(false),
]
// #endregion example
