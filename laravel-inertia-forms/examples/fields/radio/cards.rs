// #region example
use erag_inertia_forms::SelectOption;
use erag_inertia_forms::fields::Radio;
use erag_inertia_forms::prelude::*;

Radio::make("shipping")
    .options([
        SelectOption::new("standard", "Standard").description("3 to 5 business days, free"),
        SelectOption::new("express", "Express").description("Next business day, $12"),
        SelectOption::new("pickup", "Store pickup").description("Ready in 2 hours"),
        SelectOption::new("drone", "Drone")
            .description("Coming soon")
            .disabled(true),
    ])
    .default("standard")
    .columns(2)
    .required()
// #endregion example
