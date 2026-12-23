// #region example
use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields::Combobox;
use erag_inertia_forms::prelude::*;

Combobox::make("plan")
    .placeholder("Choose a plan")
    .clearable()
    .options([
        SelectOption::new("starter", "Starter").description("One project, community support"),
        SelectOption::new("team", "Team").description("Unlimited projects, 10 seats"),
        SelectOption::new("business", "Business").description("SSO and priority support"),
        SelectOption::new("legacy", "Legacy")
            .description("No longer available")
            .disabled(true),
    ])
// #endregion example
