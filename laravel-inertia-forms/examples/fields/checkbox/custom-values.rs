// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::Checkbox;
use erag_inertia_forms::prelude::*;

fields![
    Checkbox::make("newsletter")
        .label("Send me the monthly newsletter")
        .true_value("yes")
        .false_value("no"),
    Checkbox::make("marketing_opt_in")
        .label("I’m happy to hear about offers")
        .true_value(1)
        .false_value(0),
]
// #endregion example
