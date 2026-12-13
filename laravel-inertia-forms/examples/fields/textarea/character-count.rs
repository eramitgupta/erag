// #region example
use erag_inertia_forms::fields::Textarea;
use erag_inertia_forms::prelude::*;

Textarea::make("status")
    .label("What are you working on?")
    .rows(3)
    .max_length(280)
    .show_character_count()
// #endregion example
