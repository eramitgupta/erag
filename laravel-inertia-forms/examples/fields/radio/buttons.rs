// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Radio;
use erag_inertia_forms::prelude::*;

fields![
    Radio::make("billing")
        .label("Billing period")
        .options([("monthly", "Monthly"), ("yearly", "Yearly (2 months free)")])
        .default("monthly")
        .buttons(),
    Radio::make("size")
        .options(["XS", "S", "M", "L", "XL"])
        .buttons()
        .required(),
]
// #endregion example
