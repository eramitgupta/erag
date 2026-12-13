// #region example
use erag_inertia_forms::fields;
use erag_inertia_forms::fields::{Combobox, DatePicker, Fieldset};
use erag_inertia_forms::prelude::*;

Fieldset::make("Your stay").columns(3).fields(fields![
    DatePicker::make("stay")
        .label("Check-in and check-out")
        .range()
        .months(2)
        .first_day_of_week(1)
        .min_date(laravel::time::today().to_string())
        .clearable()
        .required()
        .column_span(2),
    Combobox::make("guests")
        .options([(1, "1 guest"), (2, "2 guests"), (3, "3 guests"), (4, "4 guests")])
        .default(2),
])
// #endregion example
