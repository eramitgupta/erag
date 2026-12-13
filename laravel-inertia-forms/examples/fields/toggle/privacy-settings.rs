// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, Toggle};
use erag_inertia_forms::prelude::*;

Fieldset::make("Privacy").fields(fields![
    Toggle::make("status")
        .label("Account")
        .true_value("active")
        .false_value("paused")
        .on_label("Active")
        .off_label("Paused")
        .default("active"),
    Toggle::make("profile_public")
        .label("Public profile")
        .on_label("Anyone can view your profile")
        .off_label("Only you can view your profile"),
    Toggle::make("show_email")
        .label("Show my email on my profile")
        .visible_when("profile_public", true),
])
// #endregion example
