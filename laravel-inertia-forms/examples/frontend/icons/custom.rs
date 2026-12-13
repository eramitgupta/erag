// #region example
use erag_inertia_forms::Icon;
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Submit, TextInput};
use erag_inertia_forms::prelude::*;

// Usually in a `booted` callback in src/app.rs, or in src/config/inertia_forms.rs.
Icon::register(
    "brandMark",
    r#"<circle cx="12" cy="12" r="9"/><path d="M8 12h8M12 8v8"/>"#,
)?;

fields![
    TextInput::make("project").required(),
    Submit::make("Create project").icon("brandMark"),
]
// #endregion example
