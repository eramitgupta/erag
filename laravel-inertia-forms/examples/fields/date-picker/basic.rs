// #region example
use erag_inertia_forms::fields::DatePicker;
use erag_inertia_forms::prelude::*;
use laravel::time::{Dates, ToSpan};

DatePicker::make("birthday")
    .label("Date of birth")
    .min_date("1920-01-01")
    .max_date(laravel::time::today().minus(18.years()).to_string())
    .help("You must be at least 18.")
    .required()
// #endregion example
