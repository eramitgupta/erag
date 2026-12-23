// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{TextInput, Textarea};
use erag_inertia_forms::prelude::*;

fields![
    TextInput::make("subject").required().max_length(120),
    Textarea::make("description")
        .required()
        .rows(3)
        .auto_resize()
        .min_length(20)
        .max_length(2000)
        .show_character_count()
        .placeholder("What happened, and what did you expect to happen?"),
    Textarea::make("steps")
        .label("Steps to reproduce")
        .auto_resize()
        .placeholder("1. Open the dashboard\n2. Click Export")
        .help("Optional, but it helps us fix it faster."),
]
// #endregion example
