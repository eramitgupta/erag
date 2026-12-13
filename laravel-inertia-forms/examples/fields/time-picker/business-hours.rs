// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Fieldset, TimePicker};
use erag_inertia_forms::prelude::*;

Fieldset::make("Opening hours").columns(2).fields(fields![
    TimePicker::make("opens_at")
        .min_time("06:00")
        .max_time("12:00")
        .minute_step(30)
        .default("09:00")
        .required(),
    TimePicker::make("closes_at")
        .min_time("12:00")
        .max_time("23:30")
        .minute_step(30)
        .default("18:00")
        .required(),
])
// #endregion example
