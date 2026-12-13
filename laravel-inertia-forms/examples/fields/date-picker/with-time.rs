// #region example
use erag_inertia_forms::fields::DatePicker;
use erag_inertia_forms::prelude::*;
use laravel::time::Dates;

DatePicker::make("meeting_at")
    .label("Meeting")
    .with_time()
    .min_date(laravel::now().format("%Y-%m-%dT%H:%M"))
    .clearable()
    .required()
// #endregion example
