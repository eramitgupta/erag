// #region example
use erag_inertia_forms::fields::TimePicker;
use erag_inertia_forms::prelude::*;

TimePicker::make("reminder_at")
    .label("Daily reminder")
    .minute_step(15)
    .clearable()
// #endregion example
