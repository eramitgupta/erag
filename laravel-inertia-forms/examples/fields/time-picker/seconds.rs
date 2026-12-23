// #region example
use erag_inertia_forms::fields::TimePicker;
use erag_inertia_forms::prelude::*;

TimePicker::make("start_time")
    .label("Race start")
    .with_seconds()
    .minute_step(1)
    .min_time("07:00:00")
    .max_time("09:30:00")
    .help("Between 07:00 and 09:30, to the second.")
    .required()
// #endregion example
